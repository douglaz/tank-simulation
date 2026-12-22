# Use the release compiler matching Mathlib's binary cache.
{ stdenv, fetchurl, zstd, patchelf, openssl }:
stdenv.mkDerivation rec {
  pname = "lean4-bin";
  version = "4.35.0";
  src = fetchurl {
    url = "https://github.com/leanprover/lean4/releases/download/v${version}/lean-${version}-linux.tar.zst";
    hash = "sha256-colZekRUMkbJInuMrlAXZ+CVzhf21Ei5X8So3Jcmj20=";
  };
  nativeBuildInputs = [ zstd patchelf ];
  dontStrip = true;
  dontPatchELF = true;
  dontConfigure = true;
  dontBuild = true;
  installPhase = ''
    mkdir -p "$out"
    cp -r . "$out"
    cd "$out/bin"
    for f in *; do
      if patchelf --print-interpreter "$f" >/dev/null 2>&1; then
        patchelf --set-interpreter "$(cat $NIX_CC/nix-support/dynamic-linker)" "$f"
      fi
    done
    cat > cc <<EOF
    #!${stdenv.shell}
    exec ${stdenv.cc}/bin/cc -L${openssl.out}/lib "\$@" -L$out/lib
    EOF
    chmod +x cc
    ln -sf ${stdenv.cc}/bin/ar llvm-ar
  '';
}
