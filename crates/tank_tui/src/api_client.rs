use std::io::Read;

use anyhow::{bail, Context};
use reqwest::blocking::Client;
use serde_json::Value;
use tank_core::{PlayerAction, SaveFile, TankSnapshot};

use crate::{printable, MAX_SAVE_BYTES};

#[derive(Debug, Clone)]
pub struct ApiClient {
    client: Client,
    base_url: String,
}

#[derive(serde::Serialize)]
struct StepRequest {
    hours: u32,
}

#[derive(serde::Deserialize)]
struct ApiErrorBody {
    error: String,
}

impl ApiClient {
    pub fn new(base_url: &str) -> anyhow::Result<Self> {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .context("failed to build HTTP client")?;
        Ok(Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
        })
    }

    pub fn get_snapshot(&self) -> anyhow::Result<TankSnapshot> {
        let resp = self
            .client
            .get(format!("{}/snapshot", self.base_url))
            .send()
            .context("GET /snapshot failed")?;
        parse_snapshot_value(json(resp, "snapshot")?)
    }

    pub fn step_hours(&self, hours: u32) -> anyhow::Result<TankSnapshot> {
        let resp = self
            .client
            .post(format!("{}/time/step", self.base_url))
            .json(&StepRequest { hours })
            .send()
            .context("POST /time/step failed")?;
        parse_snapshot_value(json(resp, "step response")?)
    }

    pub fn apply_action(&self, action: &PlayerAction) -> anyhow::Result<()> {
        let resp = self
            .client
            .post(format!("{}/actions", self.base_url))
            .json(action)
            .send()
            .context("POST /actions failed")?;
        check_status(resp)?;
        Ok(())
    }

    pub fn get_save(&self) -> anyhow::Result<SaveFile> {
        let resp = self
            .client
            .get(format!("{}/save", self.base_url))
            .send()
            .context("GET /save failed")?;
        let text = String::from_utf8(body(check_status(resp)?)?)?;
        SaveFile::from_json(&text).context("the server sent a save that cannot be loaded")
    }

    pub fn post_load(&self, save: &impl serde::Serialize) -> anyhow::Result<TankSnapshot> {
        let resp = self
            .client
            .post(format!("{}/load", self.base_url))
            .json(save)
            .send()
            .context("POST /load failed")?;
        parse_load_response(json(resp, "load response")?)
    }

    pub fn get_source_water_ids(&self) -> anyhow::Result<Vec<String>> {
        let resp = self
            .client
            .get(format!("{}/source-water", self.base_url))
            .send()
            .context("GET /source-water failed")?;
        // As they are, for a water change names one of them.
        serde_json::from_slice(&body(check_status(resp)?)?)
            .context("failed to parse source water IDs")
    }
}

fn check_status(resp: reqwest::blocking::Response) -> anyhow::Result<reqwest::blocking::Response> {
    let status = resp.status();
    if status.is_success() {
        return Ok(resp);
    }
    let error =
        body(resp).and_then(|body| Ok(serde_json::from_slice::<ApiErrorBody>(&body)?.error));
    if let Ok(error) = error {
        bail!("HTTP {status}: {error}");
    }
    bail!("HTTP {status}")
}

/// What a server sends, as far as a file of a save may be long.
fn body(resp: reqwest::blocking::Response) -> anyhow::Result<Vec<u8>> {
    let mut body = Vec::new();
    resp.take(MAX_SAVE_BYTES + 1).read_to_end(&mut body)?;
    anyhow::ensure!(
        body.len() as u64 <= MAX_SAVE_BYTES,
        "the server sent more than 16 MiB"
    );
    Ok(body)
}

/// A successful answer for the screen, without what a terminal takes for a command.
fn json(resp: reqwest::blocking::Response, what: &str) -> anyhow::Result<Value> {
    let mut answer = serde_json::from_slice(&body(check_status(resp)?)?)
        .with_context(|| format!("failed to parse {what} JSON"))?;
    make_printable(&mut answer);
    Ok(answer)
}

fn make_printable(value: &mut Value) {
    match value {
        Value::String(text) => *text = printable(text),
        Value::Array(items) => items.iter_mut().for_each(make_printable),
        Value::Object(fields) => fields.values_mut().for_each(make_printable),
        _ => {}
    }
}

fn parse_load_response(mut value: Value) -> anyhow::Result<TankSnapshot> {
    let snapshot = value
        .as_object_mut()
        .and_then(|object| object.remove("snapshot"))
        .context("load response missing snapshot")?;
    serde_json::from_value(snapshot).context("failed to deserialize load snapshot")
}

fn parse_snapshot_value(value: Value) -> anyhow::Result<TankSnapshot> {
    serde_json::from_value(value).context("failed to deserialize snapshot")
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Map};
    use tank_core::{
        rng::SimSeed, TankState, ESTIMATED_TDS_OMITTED_CONTRIBUTORS,
        ESTIMATED_TDS_TRACKED_MAJOR_IONS, LEGACY_SNAPSHOT_CHEMISTRY_FIELD_ALIASES,
    };

    use super::{parse_load_response, parse_snapshot_value, ApiClient};

    /// What `call` gets from a server that answers one request, with a body of `sent` bytes, by `answer`.
    fn answered<T>(
        sent: usize,
        status: &str,
        answer: &[u8],
        call: impl FnOnce(&ApiClient) -> anyhow::Result<T>,
    ) -> anyhow::Result<T> {
        use std::io::{BufRead, BufReader, Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let client = ApiClient::new(&format!("http://{}", listener.local_addr().unwrap())).unwrap();
        std::thread::scope(|scope| {
            scope.spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                let mut request = BufReader::new(&mut stream);
                let mut line = String::new();
                while request.read_line(&mut line).unwrap() > 0 && line != "\r\n" {
                    line.clear();
                }
                request.read_exact(&mut vec![0; sent]).unwrap();
                let head = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\n\r\n",
                    answer.len()
                );
                stream.write_all(head.as_bytes()).unwrap();
                // A client that has enough hangs up.
                let _ = stream.write_all(answer);
            });
            call(&client)
        })
    }

    #[test]
    fn load_surfaces_the_server_rejection_reason() {
        let save = json!({"schema_version": 20});
        let reason = br#"{"error":"save schema 20 is newer than supported version 19"}"#;
        let error = answered(
            save.to_string().len(),
            "400 Bad Request",
            reason,
            |client| client.post_load(&save),
        );
        assert!(error
            .unwrap_err()
            .to_string()
            .contains("save schema 20 is newer"));
    }

    #[test]
    fn a_save_of_a_server_passes_the_checks_of_a_file() {
        let save = tank_core::SaveFile::new(TankState::new(SimSeed(7)), vec![]);
        let read = |answer: &[u8]| answered(0, "200 OK", answer, |client| client.get_save());
        assert_eq!(read(&serde_json::to_vec(&save).unwrap()).unwrap(), save);
        let mut long = serde_json::to_vec(&save).unwrap();
        long.resize(17 << 20, b' ');
        let mut wrong = serde_json::to_value(&save).unwrap();
        wrong["state"]["water"]["nitrate_mg_n_total"] = json!(-1.0);
        for (answer, reason) in [
            (long, "more than 16 MiB"),
            (serde_json::to_vec(&wrong).unwrap(), "nitrate_mg_n_total"),
        ] {
            let error = format!("{:#}", read(&answer).unwrap_err());
            assert!(error.contains(reason), "{error}");
        }
        let ids = |client: &ApiClient| client.get_source_water_ids();
        assert_eq!(
            answered(0, "200 OK", br#"["a\tb"]"#, ids).unwrap(),
            ["a\tb"]
        );
    }

    fn canonical_snapshot_value(seed: SimSeed) -> serde_json::Value {
        let snapshot = tank_core::TankSnapshot::from_state(&TankState::new(seed));
        serde_json::to_value(&snapshot).expect("snapshot should serialize")
    }

    fn legacy_snapshot_value(seed: SimSeed) -> serde_json::Value {
        let mut value = canonical_snapshot_value(seed);
        let object = value
            .as_object_mut()
            .expect("serialized snapshot should be an object");
        for (legacy, canonical) in LEGACY_SNAPSHOT_CHEMISTRY_FIELD_ALIASES {
            let canonical_value = object
                .remove(canonical)
                .expect("compatibility test expects canonical chemistry field");
            object.insert(legacy.to_string(), canonical_value);
        }
        value
    }

    fn enriched_api_snapshot_value(seed: SimSeed) -> serde_json::Value {
        let mut value = canonical_snapshot_value(seed);
        let object = value
            .as_object_mut()
            .expect("serialized snapshot should be an object");
        for (legacy, canonical) in LEGACY_SNAPSHOT_CHEMISTRY_FIELD_ALIASES {
            let canonical_value = object
                .get(canonical)
                .cloned()
                .expect("compatibility test expects canonical chemistry field");
            object.insert(legacy.to_string(), canonical_value);
        }
        object.insert(
            "chemistry_field_semantics".to_string(),
            json!({
                "tan_mg_n_per_l": "Total ammonia nitrogen, mg N/L.",
                "estimated_tds_7_ion_mg_per_l": "Estimated TDS from 7 tracked major ions only, in mg/L."
            }),
        );
        object.insert(
            "estimated_tds_scope".to_string(),
            json!({
                "tracked_major_ions": ESTIMATED_TDS_TRACKED_MAJOR_IONS,
                "omitted_contributors": ESTIMATED_TDS_OMITTED_CONTRIBUTORS,
            }),
        );
        object.insert(
            "legacy_chemistry_aliases".to_string(),
            serde_json::Value::Object(Map::from_iter(
                LEGACY_SNAPSHOT_CHEMISTRY_FIELD_ALIASES
                    .into_iter()
                    .map(|(legacy, canonical)| (legacy.to_string(), json!(canonical))),
            )),
        );
        value
    }

    #[test]
    fn parses_legacy_snapshot_chemistry_field_names() {
        let expected = tank_core::TankSnapshot::from_state(&TankState::new(SimSeed(777)));
        let value = legacy_snapshot_value(SimSeed(777));

        let parsed = parse_snapshot_value(value).expect("legacy snapshot should deserialize");

        assert_eq!(parsed, expected);
    }

    #[test]
    fn parses_pre_stage_snapshot_payloads_without_stage_totals() {
        let expected = tank_core::TankSnapshot::from_state(&TankState::new(SimSeed(778)));
        let mut value = canonical_snapshot_value(SimSeed(778));
        let object = value
            .as_object_mut()
            .expect("serialized snapshot should be an object");
        object.remove("total_shrimp_count");
        object.remove("sub_adult_count");

        let parsed = parse_snapshot_value(value).expect("pre-stage snapshot should deserialize");

        assert_eq!(parsed, expected);
    }

    #[test]
    fn keeps_canonical_snapshot_fields_when_legacy_aliases_are_also_present() {
        let expected = tank_core::TankSnapshot::from_state(&TankState::new(SimSeed(888)));
        let mut value = serde_json::to_value(&expected).expect("snapshot should serialize");
        let object = value
            .as_object_mut()
            .expect("serialized snapshot should be an object");
        for (legacy, _canonical) in LEGACY_SNAPSHOT_CHEMISTRY_FIELD_ALIASES {
            object.insert(legacy.to_string(), json!(-999.0));
        }

        let parsed = parse_snapshot_value(value).expect("canonical snapshot should deserialize");

        assert_eq!(parsed, expected);
    }

    #[test]
    fn parses_enriched_api_snapshot_response() {
        let expected = tank_core::TankSnapshot::from_state(&TankState::new(SimSeed(889)));
        let value = enriched_api_snapshot_value(SimSeed(889));

        let parsed = parse_snapshot_value(value).expect("enriched API snapshot should deserialize");

        assert_eq!(parsed, expected);
    }

    #[test]
    fn parses_load_response_with_legacy_snapshot_chemistry_field_names() {
        let expected = tank_core::TankSnapshot::from_state(&TankState::new(SimSeed(999)));
        let body = json!({ "snapshot": legacy_snapshot_value(SimSeed(999)) });

        let parsed = parse_load_response(body).expect("legacy load response should deserialize");

        assert_eq!(parsed, expected);
    }

    #[test]
    fn parses_load_response_with_enriched_api_snapshot() {
        let expected = tank_core::TankSnapshot::from_state(&TankState::new(SimSeed(1000)));
        let body = json!({
            "status": "loaded",
            "snapshot": enriched_api_snapshot_value(SimSeed(1000)),
        });

        let parsed = parse_load_response(body).expect("enriched load response should deserialize");

        assert_eq!(parsed, expected);
    }
}
