# Browser interface

The page shows one simulated tank in three dimensions and fills the window with
it. Everything on screen follows the engine's state. The page runs the engine
itself as WebAssembly, so static files are the only hosting requirement.

## Build and run locally

From the repository root, build the release bundle in the Nix development shell.

```sh
nix develop -c sh crates/tank_web/build.sh
```

Serve the resulting `dist/` directory over HTTP. With Python 3 installed, run
the following command and open <http://127.0.0.1:8000/>.

```sh
python3 -m http.server 8000 --bind 127.0.0.1 --directory dist
```

A recent browser with WebAssembly and WebGL 2 is required to see the tank.

- Without WebAssembly, for example with JavaScript optimizations (JIT) turned
  off, the page says so instead of loading.
- Without WebGL 2 the page works and describes the tank in words where the
  picture would be.
- If the browser drops the graphics, while the page loads or later, the
  simulation carries on and **Draw the tank again** brings the picture back.
- A start that takes more than 10 seconds shows a note while loading continues.
- An error appears above the page until you dismiss it. A long one scrolls from
  its first line.

## First screen

Setup asks **Which shrimp?**, then **Which tank?**. Press **Start**: the lamp
comes on and time runs as in life. A hint beside the player buttons says how to
speed it up while time runs, until this browser's first press of a speed button.

- Pick one of six groups, or type a common or Latin name. Each card is a colour
  line, and one tap picks it with its species. A group shows six cards until you
  ask for all.
- Below the cards are the adult size, the water the species wants and what a
  beginner should know. The young of Amano and four others need salt water, so
  those colonies do not grow.
- While you have picked neither a tank nor its water, bed or heater, the tank
  that suits the shrimp comes with it, and the page lists what that changed.
- A tank you picked stays. When it does not suit the shrimp, the engine's reasons
  appear with one button that switches to a fitting tank and names every change.
  You can also start as it is.

| Tank | Made for |
|---|---|
| Medium planted | Neocaridina, Amano and most others. Aged planted soil, 25 °C. |
| Bee tank | Bee, tiger and stream species. Soft water in balance with its active soil, rosettes, 22 °C. |
| Sulawesi tank | Lake species. Rocks, few plants, warm hard water, 28 °C. |
| Nano cycle | Watching a filter mature, without shrimp at first. |
| Warm room | A 29 °C room. |

One tank holds one species, fixed once it starts.

**Size, water and equipment** holds tank size, fill level, substrate, source
water, plants, stock, light, filter, heater, air and the seed. The substrate
choice sets the depth and whether planted soil is fresh or aged. The scenario sets room temperature, which you can
change in **Care** after starting. The same seed, choices and timed care replay
the same run. **Stone** picks what the rocks look like. **Start a comparison**
opens two copies of the tank, and **Load a save** opens a file. With a tank
already open, **Start** reads **Replace your tank** and **Back to your tank**
returns to it unchanged.

## Watching the tank

- The phone opens close to the front pane. Drag sideways to see the ends, pinch or turn the wheel to zoom.
- Tap a shrimp to watch it up close, or use **Watch one up close** in the Shrimp
  tab. The label gives its colour line, Latin name and stage. **Whole tank** or
  Escape goes back.
- The clock's bar shows the hours of light to the minute, and the line below it says how the
  tank is doing: what stresses the shrimp, deaths in the last two days, failing
  plants, eggs, or readings outside their usual range. When plants and algae alone take pH
  above the range and it was back within it when the light last came on, or does the
  shrimp no harm, it says that the pH needs no action. A save holds no past readings,
  so after a load the page says that it will show within a day. The planted tank opens with
  such a pH, because CO₂ has left its water overnight
  ([why](REALISM_M19.md#midday-ph)).
- Deaths are told by what a keeper can see. In a full tank most of the dead are hatchlings
  under 5 mm, lost to chance and the crowd, and hardly anybody sees one. Usual
  hatchling losses have their own sentence when the detail has no other concern.
  Visible shrimp that died of age or chance are mentioned in the detail, unless stress or
  failing plants are to be told. Their deaths take
  the title if at least a tenth as many died in two days as are left and no reading is out
  of range, so the loss of one among ten is easy to see. Harmful losses can take the title at any share.
  **Shrimp are dying** appears when within two days a tenth as many shrimp of 5 mm and more
  died as are left, and at least two or one of hunger, bad water or a failed molt. It also
  appears when those three took a tenth as many hatchlings as are left, and at least three,
  or two where at most one hatchling is left. The shares are choices. The engine tells who
  was under 5 mm and what took each. These recent tallies start afresh after loading a save.
- The top readings show temperature, pH, total ammonia nitrogen and oxygen on
  scales with the good range marked. Tap one for all readings. The good ranges
  are those of the tank's species, also when a comparison holds two.
- The **Shrimp** tab sets what the species wants beside the present water, and
  switches between the colour lines of that species.

**Details** opens the tabs, and **Menu** (☰ on phones) opens saves, comparison,
a new tank, motion, equipment, the seed and a description of the tank in words.

## Time

A new tank opens in the morning, at the first hour of its own light, or at 08:00
without light. The engine still runs it from day 0, 00:00 up to there, so the tank
is the one the [API](API.md) gives with the same seed. Charts and a comparison
begin at the opening hour.

Time then runs in real time: one second is one second. The buttons carry the
signs of a cassette or music player, and the one in force is lit.

| Button | Speed |
|---|---|
| Two bars | Paused |
| One triangle | Real time |
| Two triangles | 1 hour a second |
| Three triangles | 1 day a second |
| Four triangles | 7 days a second |

Pressing a speed while paused starts time at that speed, and Space pauses and
goes on at the last one. Every tank opens in real time; a loaded save or a
comparison waits for a speed button. While paused, the buttons with a triangle
and a bar skip 1 hour, 1 day or 7 days. **Pause** then reads **Stop**, which ends
the skip and keeps the hours already done. While paused, shrimp show the length
they have reached as the clock skips ahead. As time runs their growth is gradual.

The engine runs whole hours, each when the clock has used it up. The minutes in
between belong to the page: they carry on through a pause, a skip or another
speed, and the clock never goes back. The clock of a comparison side that stops stays
where it was. A hidden tab stops time, with no catching
up, and a frame that takes longer than a second counts as one second.

Each frame starts simulated hours within a 5 ms slice. An hour runs to
completion: the slowest one measured in a year of each of five tanks took 0.16 ms
on a laptop, and 0.21 ms before the browser had optimized the engine. At high
speeds the clock waits for the engine. Time stops at the simulation's clock limit.

## Care

The picture shows each tap on the dock at once, at any speed. The readings follow
when the engine runs the hour under way, which in real time can take up to an
hour. The care counts from the start of that hour, once, and the result is the
same at every speed.

| Button | What a tap gives |
|---|---|
| **Feed** | A pinch: 0.02 g for *Neocaridina* and all larger species, and less for smaller ones [by their appetite](REALISM_M32.md#the-ration), as 0.014 g for Bee shrimp and 0.004 g for Cardinals. The Care tab gives any amount. |
| **Shrimp** | Five adult shrimp. |
| **Light** | Off sets the photoperiod to 0 h. On restores the last photoperiod and intensity above zero, or 8 h and 0.70 when the tank has none to return to. |
| **Water** | A 25% water change with the source water selected in the Care tab. |
| **Air** | Off disables aeration. On restores the last intensity above zero, or 0.40. |
| **Glass** | Opens the choice of a pane: Front, Back, Left, Right or All, each with how overgrown it is. A tap on one scrapes all algae and nearly all biofilm off it. The row above chooses the part: Whole, Middle, Upper half, Lower half, or Rub. **Done** or Escape brings the other buttons back. |

What is scraped off settles as fine detritus, which a siphon removes, and stones and wood keep what grows on
them. The Care tab cleans a pane by any fraction. How overgrown a pane is counts algae and biofilm together:
*clean* where shrimp find nothing, *thin film* below 1 g/m² and *thick film* above it while algae are few, then
*light green*, *green* from a fifth and *thick green* from three fifths of what a pane can carry.

A line above the dock confirms the tap and says when the readings follow, such as
"Readings follow at 09:00". In real time and while paused it stays until then.
Tapping Light, Air or the same pane again before the hour runs takes the first
tap back and leaves every setting as it was, a custom photoperiod or zero
intensity included, also after a load of a save in which the tap waits. There a tap that
turned the light on by two settings gives back only the second, as the first may come from the Care tab. Queueing a
newer setting for the same light or air in the Care tab ends this undo. The next tap then
toggles what is queued instead. A save keeps the air intensity while air is
off, but not the photoperiod of a light that is off.

The **Care** tab has every action with its full range. Feeding, water, shrimp,
light, air, filter flow and clean glass show at once from there too; trimming, cleaning the filter and temperatures
show with the readings. **Filter flow** has a button each for gentle, normal and strong. A tap queues it for the next hour, the same one
again takes it back, and another takes its place. A flow that is none of the three, from a file, a rule or the form, is told in
tank volumes an hour. The selected source water
starts as the one picked at setup. A loaded save starts with `moderate`, or the
first source in its catalog when it has no `moderate`.

### Rub a part of the front pane

**Rub** wipes the front pane where a finger or the mouse passes over it. Beside a shrimp it goes back to the whole tank first, seen from the front. The view does
not turn meanwhile. Two fingers zoom and also move the view along and up or down, which brings each part of the pane
clear of the controls on a phone too. With one pointer, drag from beside the pane; from the keyboard, use the arrow
keys on the tank. None of them wipes anything. The glass clears in the next picture, along the stroke, as wide as a
scraper of 5 cm in the tank. **Undo** takes the rubbing back and **Done** or Escape ends it. All strokes until then, or
until the hour turns, are one care action, "Clean glass 1 · front pane, 22% of it rubbed".

The other three panes are cleaned whole or by a named part. The view turns by 35° at most, so the side panes are always
seen nearly edge-on, and plants stand before the back pane. The named parts do the same from the keyboard and
with a screen reader, on every pane, and the Care tab has them too. The description of the tank gives how much of a
pane is clean and how much is green. [What grows back and where shrimp go](REALISM_M25.md).

## What the picture shows

The bridge in `crates/tank_web/src/scene.rs` derives the values below from the
engine. The drawing only places and colours things. [What the drawing
represents](SPECIES.md) lists the features each species is drawn with.

| Cue | What it shows |
|---|---|
| Tank | Length, width and height from the geometry, and water up to the fill height. |
| Substrate | The combined depth of the layers. The top layer sets the colour and grain: sand, gravel, active planted soil or coarse porous rock. Gravel is pale, or black in a rocky tank of clear shrimp ([why](SPECIES.md#gravel-and-wood)). |
| Plants | Stem plants (*Rotala*, *Ludwigia*, *Hygrophila*) and rosettes (*Cryptocoryne*, *Helanthium*). Their number and size grow with the guild's biomass, up to the size drawn when the plant crowding index reaches 1. They yellow and brown as the guild's health index falls. A guild without biomass is not drawn. |
| Moss | Java moss, or Christmas moss with shrimp of soft water, on the tops of branches and the shoulders of stones. It spreads from tied tufts as its biomass nears a full cover of the stones and wood, and thickens more slowly than it spreads. The brown crumbs in it are only drawn. |
| Water | Haze from the model's light extinction above clear water. Suspended algae tint it green, dissolved organics amber and fine detritus grey-brown. |
| Glass algae | Green patches on each pane, and on stones and wood, as dense as the share of its own periphyton capacity in use. They are thicker near the lamp and on upper sides. The front pane greens like the others and veils the tank until someone cleans it. From three tenths of the capacity, where about half of the shrimp no longer stand out, the line at the tank says so and names the Glass button, through the night too, when grazing takes a little back. A cleaned pane is clean at once, also in a pause and with less motion. Biofilm is not visible, so shrimp may graze glass that looks clean. |
| Day and night | The lamp follows the photoperiod, centred on noon, to the minute, and its intensity. It starts to fade at that minute and takes about a second of real time, so at 1 hour/s the picture is some simulated minutes behind. The engine counts the lit part of each hour when it runs that hour, so the readings follow then. At 1 day/s and faster the lamp stays on, so that days do not flicker. |
| Daylight | The room around the tank is light by day and dark by night, by the clock of the tank and whatever the lamp does. It gets light from 05:00 to 09:00 and dark from 15:00 to 19:00, with sunrise and sunset near 6 and 18; these hours are a choice. With the lamp off by day the tank is seen by the light of a window: softer, with quieter colours, without rays or ripples of light. With the lamp on, the room looks darker beside it, and only a little lighter than at night. At 1 day/s and faster it stays day. With reduced motion the light changes on the hour. Daylight is only drawn: shrimp keep to the lamp, and plants and algae get no light from the room, as the engine has none. |
| Filter | Glass pipes whose outflow follows **Filter flow** and slows as the filter clogs. Absent when the filter is off. |
| Film on the water | Patches that dull the surface where the water stands calm, by the grams that the engine has there. |
| Air | An air stone with rising bubbles while air is on, more of them at higher intensity. |
| Shrimp | Up to 112 in the sample at full quality. Low quality and floors of 1,080 cm² or less draw up to 60. Beyond that floor area, the sample allows more room for smaller adult bodies. The 60 × 30 cm Medium Planted draws 83 if its adults are all full-size and more when they are still growing. The number below the clock says how many more live in the tank. The sample blends in and out as it changes. Of a larger colony the drawn are about as many young, medium and large ones as there are among all that can be seen, those above 5 mm. Twenty hatchlings count as one of them; when there are spare places in the sample, more hatchlings take them. Females, males, sub-adults and juveniles differ in build. Each one drawn stands for a part of its stage, the largest first, and is as long as the body of its brood makes it: the cube root of its share of a full-grown one. An adult that loses weight stays as long as it was. New adults swim in from the surface, up to the number bought. When a crowded drawing has no new adult place, one swims in using a spare drawing place. It can replace a full-grown shrimp of its sex outside the picture, or blend into the undrawn colony while the shrimp in view stay. Other newcomers to a stage have grown up in the tank. Berried females carry eggs until the count falls, those that laid first lose theirs first. New eggs go to the females that shed that night, and who carries eggs does not shed. The saddle, the patch of ripe eggs behind the head that shows through a clear body, marks one that is likely to lay at her next molt. When a female is outside the sample, or her shell is not among the twelve drawn, another female may get the eggs. When one clutch hatches and another is laid in the same night the count stands, and so do the eggs. |
| Stress | Shrimp turn pale and slow when water crosses one of the model's stress thresholds: free ammonia above the species' threshold, effective nitrite hazard above 0.5 mg N/L, dissolved oxygen below 5 mg/L, water above 30 °C, or more than 4 °C below the species' optimal minimum. For a *Caridina*, pH or KH well outside its range counts too. |
| Dead shrimp | Up to six of 5 mm and more lie on the bed and fade over 48 simulated hours. Nobody would see a dead hatchling. The engine counts the dead of each hour, those of failed molts too. Deaths before a load or a fork are not shown, nor named as hunger. |
| Empty shells | Up to twelve, those that are easiest to see, from shrimp of at least 35% of the grown length. Each is a clear, hollow copy of its shrimp, by sex and length, split behind the carapace, with legs and feelers in it. It lies on its side on the bed, on a broad leaf or in the lawn, near where its shrimp stood, and fades with what the engine has left of it. Shrimp close by may walk to it and pick at it, and a strong flow pushes it a little. In real time and at 1 hour/s the first three of a night are seen to be shed, where there is room: the shrimp strains, its front comes up out of the split, a flick frees the tail, and it keeps still for six simulated hours. At faster speeds the shell is simply there. The line at the tank says once for half a minute that it is no dead shrimp; a loaded tank says it again. [What this is taken from](REALISM_M31.md#on-the-page) |
| Care | Food sinks, a portion for each feed, and stays on the bed until 6 simulated hours after a feed; in a skip, or at 1 day/s and faster, it lands at once. Fresh water streams in for 6 hours after a water change, at most 30 seconds of watching. At any speed a frame stops at the hour that brings one, so it is always seen. Loading a save recovers both from retained events. |

The seed places stones, wood, plants and grains, so the same tank looks the same
after a reload. The drawing has its own random numbers and never touches the
simulation's.

The colour line and the stone are only drawn. Neither changes the simulation, and
neither is in a save: the browser remembers one line for each species and one
stone for each kind of tank. A save brings its species, drawn as that species'
first line when this browser has no choice for it. A tank with much hardscape, as
the Sulawesi tank, is drawn as a rocky lake bed without driftwood.

### How shrimp move

Shrimp move in real time at every clock speed. They spend most of the day on their feet: the front
claws pick, the body shifts by a step or two or turns on the spot, and now and then the animal
walks a few body lengths. Everything solid is ground to them: the bed, stones, wood on all sides,
all four panes, and the underside of the water's surface where a film lies there. They walk from one to the next where they
meet. They keep off the filter pipes. Of leaves they use the broad ones of rosettes: they climb the stalk
from the bed or land on the blade, stand on its upper or lower side while it sways, walk round its edge, and back down
or swim off. Leaves that lie against wood or reach a pane stay empty, and so do those too small for the shrimp. A leaf
sways as far as the smallest are long, so beside wood or a stone they keep to where it does not touch
in the flow of that moment, and where a stronger one carries it further they stay outside. The legs keep time with the ground
they cover, and off a leaf or over an edge the back turns by 2.5 rad a second at most. Few of the young climb the glass.

Moss is their cover. They sit low in it, most of all where it is thick and where fronds stand before them, at the back of
stones and under branches too, so with much moss about half are out of sight: a leg, a back or the feelers show now and then. The
young hide more than the grown. They come out for given food and go back within minutes, mostly on foot. The watched shrimp
does not hide ([why, and the counts](REALISM_M48.md#shrimp-in-the-moss)).

Swimming is the exception. The swimmerets beat, the legs fold, and the water slows every start,
turn and stop; the animal comes down feet first on any surface. A tail flip backwards is rarer still:
it needs a cause, such as a bump or fresh water poured in. Males swim more than females and berried
females least, the young stay low, and stressed shrimp do less and do it slower. Food draws them, young and old, on
foot when it is near and a way leads there, along the wood or down the stone and over the bed, and by a
slow swim when it is not. The young swim at most 16 body lengths at a time, about a quarter of a minute, and come to
food that is further in stages, with a rest or a few steps between, and so to a place to graze when they find none close by.
One that time and again finds no way out of a nook on foot, and sees no place to swim to from where it stands, looks from the mouth of the nook
for one at least four lengths from its old place. After 20 seconds without one it takes hold wherever it can, in the nook too. The drawing decides all of this; the engine
does not know where a shrimp is.

| What | Drawn as | Taken from |
|---|---|---|
| Share of the day spent swimming | About 3%, males most, berried females least | 1.7% by day in *N. davidi*: males 2.6%, females 1.5%, berried 0.8% ([Nauplius 31, 2023](https://www.scielo.br/j/nau/a/PwFWjsCR64qPNSfGgYPK3xv/?lang=en)) |
| Swimming | About 1 to 2 body lengths a second, body nearly level with the head a little up, swimmerets beating 3 to 6 times a second in a wave from back to front | Films of *Neocaridina* and [metachronal swimming](https://en.wikipedia.org/wiki/Metachronal_swimming) |
| Walking | 0.2 to 0.8 body lengths a second, in stretches with pauses | Films of *Neocaridina* in planted tanks |
| Tail flip | Up to 10 body lengths a second for under a tenth of a second, then a glide | First flip of *N. denticulata* at 0.3 m/s ([Zoological Science 25, 2008](https://doi.org/10.2108/zsj.25.355)), and of a caridean prawn in about 30 ms ([Daniel and Meyhöfer 1989](https://journals.biologists.com/jeb/article/143/1/245/5919/Size-Limits-in-Escape-Locomotion-of-Carridean)) |

Kept without food, the shrimp of the *N. davidi* study also spent nine tenths of the day in shelter.
The drawing keeps more of them in view.

### Where shrimp graze

Shrimp are where their food is. For each kind of surface the picture takes from the engine how many
grams of algae, biofilm and fine detritus a shrimp can reach on a square metre:

| Surface | Food |
|---|---|
| Panes, stones and wood | Algae and biofilm, which the engine keeps apart for each pane and for the hardscape |
| Bed | What grows on its grains, as far as the engine lets shrimp graze them, on the top layer of grains, and a fifth of the fine detritus |
| Broad leaves | What grows on plant surfaces, as far as the engine lets shrimp reach it |
| Under the water's surface | The film there |

In the engine the glass greens over in weeks. After a year shrimp keep it at a sixth to a quarter of what it would
hold without them ([measures](REALISM_M24.md)). The engine feeds them on algae, the film on the water
and fine detritus. That they also go where biofilm lies on the glass is the picture's.

A pane that was just cleaned has nothing for them: those on it move on at their usual pace, few come, and one may
still pass. Biofilm settles on it from the water. In the Medium planted tank after three months it holds two fifths
of its neighbours' biofilm after a week and nearly as much as they do after six weeks. Algae follow later: under half
of theirs after three months, as much as theirs after six.

The film is the engine's too: microbes that live on the organics which reach a calm surface, and are torn off where
the water moves ([how, and its sources](REALISM_M30.md)). The starting tanks run a filter that keeps it away, but for a faint one in the Nano cycle. **Filter
flow** in the Care panel turns it down or up with one tap: gentle moves 2 tank volumes an hour, normal 10, as every
tank starts, and strong 15. In a Medium planted tank a year old a gentle flow brings a film within two weeks. Normal
flow or the air pump ends it within a day or two. The view shows it from below and from above as patches that
drift, calm the ripples, dull what the surface mirrors and shimmer faintly under the lamp. The picture's own choices are
that 0.3 g/m² looks two thirds closed, and that it is told from 0.05 g/m² on.

A shrimp that has grazed its patch walks on to where there is more, or swims to a place drawn by lot. In that lot
a place counts by how fast the shrimp would eat there, squared, and less the farther away it is. It eats at half its
full speed at 1 g/m² and [never faster than it can](https://en.wikipedia.org/wiki/Functional_response). It stays
longer where there is more, and sets out sooner from a place much poorer than what the others have
found ([marginal value theorem](https://en.wikipedia.org/wiki/Marginal_value_theorem)). A patch that was just grazed
draws less for some minutes. Where there is next to nothing, below 0.03 g/m², shrimp pass but do not pick or stay.
Given food comes first for as long as it lies there.

Animals of this kind do follow their food: shrimp of their family gathered within five minutes on stones rich in
algae ([Pringle 1996](https://pringlelab.ecology.uga.edu/wp-content/uploads/2013/12/Pringle-1996-Freshwater-Biology.pdf)),
and grazing catfish were six to seven times as dense where algae grew about seven times as fast
([Power 1987](https://ib.berkeley.edu/labs/power/publications/Power_1987_PredatorAvoidance.pdf)). *Neocaridina* graze
biofilm ([UF/IFAS](https://ask.ifas.ufl.edu/publication/IN1301/pdf)), and more light alone gives more algae on
glass ([Santos and Rodrigues 2021](https://www.scielo.br/j/alb/a/vwq6Ts5GXTtDPbvWbGX3nsB/?lang=en)).

These numbers are choices, not measurements; they are named at the top of `www/tank/pasture.js` and `moves.js`:

| Choice | Value |
|---|---|
| Food at which a shrimp eats half as fast as it can | 1 g/m² |
| Worth of food to one hanging under a surface, or on an upright one, against one that stands | 0.16 and 0.22. Under the water's surface 0.16 for a grown one, and more for a small one by its length, as in the engine |
| Power by which worth counts | 2 |
| Swim that halves the draw of a place | 7.5 body lengths |
| A grazed patch | 40% as good; most of that is made up in 4 minutes |
| A step that a shrimp on foot does not take, as on to a pane that was just cleaned | To under 35% of the worth it stands on |

With 60 shrimp in the Medium planted tank after three months, four in ten are on the bed, almost a quarter each on
stones and wood and on the glass, and one in ten on leaves. On green panes it is four in ten, and hardly ever one where
nothing grows. Under a film of 0.4 g/m², two months after the filter of a tank a year old was turned to gentle, it is
one in fifty, up to six at once, and more of the small ones; without a film none. When the engine left algae on leaves alone, before
[M24](REALISM_M24.md), one in seven sat there.

A leaf has no discount against a stone. What it lacks is counted already: it has a small area, those too small to
stand on have no place, shrimp reach under half of what grows there, and a tilted one is worth less. Its sway moves a
shrimp at a tenth of a body length a second at most, half its slowest walk.

When days pass or the side of a comparison changes, shrimp set out from where they are. Back on a side that was shown
before are the shrimp that were drawn there, with the eggs that they carried. A tank that opens or
loads starts with everyone where its food would have them.

### Up close

A close-up stands as far back as the species is long, so a 1.2 cm Harlequin and a
6 cm Amano fill the picture alike. It looks down a little over the lawn or the bark, and along the
glass or the wood at a shrimp that clings to it; one on the front pane shows its underside. When stone
or a branch hides the shrimp, or a twig stays in front of it, the view glides round, higher or, for one
under a branch, lower to where less is in the way. Leaves and twigs between the lens and the watched shrimp are left out, softly
towards the edge; those behind it and beside it stay.

**Reduce motion** in the menu starts on when the browser asks for reduced motion
(`prefers-reduced-motion`). The picture then changes only when the tank or the view does, without gliding.
The page also stops drawing while its tab is hidden, and comes to rest shortly
after time is paused.

The resolution follows the measured frame time, between 0.75 and 2 device
pixels per CSS pixel. `?quality=test` draws a simple, small picture for software
rendering.

## History and events

Pick one of the charts and tap a legend entry to hide its line. Point at the
chart or focus it and use the arrow keys to read earlier values. History gets
coarser as the tank ages and always includes
the current reading. It starts from the loaded tank's clock.

The event log shows the engine's recent events, including hatches, failed molts,
routine deaths and water-quality warnings. Its death entry is informational when
only age, chance or crowding took shrimp. It warns when hunger or harm took some.
The counts are per life stage, with juveniles and hatchlings together as young.
Molts that succeed come on most days and stand in **Details**. Saved event text
and severity are displayed as recorded. The chemistry labels follow the [unit policy](UNITS.md).

## Saves

**Download save** keeps the tank, its seed and any care that waits for the hour,
but whole hours only: a tank saved at 08:37 opens at 08:00 with that care still
waiting. **Load a save**
accepts [the current save schema and migrates older ones](API.md#save-compatibility).
A care or time action, or a setup button, cancels an older file load that is
still pending. A refused file leaves the tank as it was.

A tank saved before [M24](REALISM_M24.md#saves) keeps the slower algae it was made with, so its glass stays nearly
bare. Start a new tank for green glass.

The browser reads saves up to 1 MiB and downloads compact JSON within the same
limit. The largest measured in 360-day runs was 44,349 bytes. A save loaded near
the limit can grow beyond it, in which case the download shows an error and the
tank stays open. The tank lives in the current tab, so download a save before
closing or reloading the page.

Replays on the same build and runtime are deterministic. Native and browser
floating-point calculations can differ in the last digits.

## Compare two care plans

Ask "what if I did X instead of Y?" by running two copies of one tank. **Compare**
forks the open tank into sides **A** and **B**, with the same state, seed,
random-number position and queued care. **Start a comparison** on the first
screen does the same with a new tank. Both open paused, so you can plan each
side's care before pressing a speed.

The picture shows one side. The board at the top gives both sides' readings, and
tapping a row shows that tank. The clock and dock follow the selected side. The tank
in view keeps its shrimp, their places and their eggs when a comparison starts from it, and when
its side is kept.

In the Care tab, choose the side, rename it (up to 12 characters) and use the
usual fields:

- **Queue for next hour** gives the care once, with the hour under way, as in a
  single tank.
- **Add rule** repeats it every N days (1–365) at hour H (0–23), starting on
  the current day. A side holds up to 12 rules. **Edit** loads a rule back
  into the fields for **Update rule**; **Remove** deletes it. Rules can change
  at any time, including while playing.

Before each simulated hour a side applies its one-off actions in the order
they were queued, then each rule due at that hour in list order. A rule is due
when the clock reads its hour on its start day or a whole number of intervals
later. In real time the picture shows a rule's care at its hour, and the readings
follow an hour later. When the engine will refuse a rule of the hour under way, the
picture shows no care for that hour, and a tap says which rule will stop the side.
**Light** and **Air** show what a rule of the hour sets, and a tap says when such a
rule overrules it.

Both sides advance to the same hour and share the frame slice. The side that is
behind runs its next hour first, so the clocks differ by at most one hour
mid-batch and match when the batch ends. If a side fails, for example because
the engine rejects a rule's action, it stops at that hour with the error shown
and the other side carries on. A failed hour queues none of that hour's rules,
so the side keeps only the one-off actions queued before it; **Keep** on a
stopped side runs those first.

- **Water**, **Shrimp** and **Plants** list A, B and B − A for every reading.
- **History** overlays both sides, with B lighter and dashed. Ticks along the
  bottom mark every action each side applied, up to the latest 960 per side. The
  event list tags each line with its side.
- **Summary** compares the 13 metrics below and holds the downloads.
- **Keep A** or **Keep B** ends the comparison and continues with that side as
  the normal tank, with its chart history. Its rules stop running. The
  selected source water stays selected if that side offers it, else the side
  starts with the water a loaded save would.

### Summary metrics

All values cover the time since the comparison started, observed at every
hourly boundary including the start. Final values are each side's latest
reading. IDs match the [experiment runner's metrics](EXPERIMENTS.md#metrics)
where one exists.

| Metric | ID | Meaning |
|---|---|---|
| Peak TAN | `peak_tan_mg_n_per_l` | Highest total ammonia nitrogen, mg N/L |
| Peak nitrite | `peak_nitrite_mg_n_per_l` | Highest nitrite, mg N/L |
| Final nitrate | `final_nitrate_mg_n_per_l` | Latest nitrate, mg N/L |
| Min dissolved oxygen | `min_do_mg_per_l` | Lowest dissolved oxygen, mg O₂/L |
| pH range | `ph_range` | Highest minus lowest pH |
| Adults, Sub-adults, Juveniles and hatchlings | `final_adult_shrimp_count`, `final_sub_adult_shrimp_count`, `final_juvenile_shrimp_count` | Latest living count in each stage |
| Survival with hatchlings | `shrimp_survival_fraction` | Living shrimp plus those removed alive, divided by those present at the start, added or hatched since, shown as a percentage. The engine provides the hatch count for each completed hour. A dash means no shrimp entered. |
| Plant biomass | `final_plant_biomass_g` | Latest total plant biomass, g |
| Algae biomass | `final_algae_biomass_g` | Latest suspended algae plus periphyton, g |
| Water changed | `water_changed_l` | Sum of each water change's percentage of the water volume at the hour it was applied, L |
| Food added | `food_added_g` | Sum of Feed amounts, modeled feed g |

### Comparison files

**Download comparison** saves `tank-comparison.json`, a small wrapper around
two standard saves. It is available once both running sides reach the same
hour, so not while one side is an hour behind mid-batch:

```json
{
  "format": "tank-comparison",
  "version": 1,
  "start_hour": 24,
  "sides": [
    {
      "name": "A",
      "rules": [],
      "totals": { "peak_tan_mg_n_per_l": 0.11, "...": 0.0 },
      "stopped": null,
      "save": { "schema_version": 25, "...": "a standard save" }
    },
    {
      "name": "B",
      "rules": [
        {
          "action": { "WaterChangePercent": { "percent": 30.0, "source_profile_id": "moderate" } },
          "every_days": 7,
          "at_hour": 0,
          "from_day": 1
        }
      ],
      "totals": { "...": 0.0 },
      "stopped": null,
      "save": { "...": "a standard save" }
    }
  ]
}
```

`start_hour` counts hours from day 0, 00:00. `totals` holds the running
values behind the summary: peak TAN and nitrite, minimum DO, minimum and
maximum pH, shrimp entrants, hatched and removed counts, litres changed and
grams fed; the counts and sums stop at the largest values a file may hold.
`stopped` holds the error that stopped a side. Each `save` is the same
document **Download save** writes, with any queued one-off care.

**Load a save** opens a file whose `format` is exactly `tank-comparison` and
that has `version`, `start_hour` and `sides` as a comparison, and anything else
as a single save. It checks each save as usual, the names, the rules (each
water change must use a source in that side's catalog), the totals (finite,
nonnegative and within what the clock allows), and that running sides share
one hour.
Totals continue from the file. Charts and care markers restart from the
loaded clock. The file must stay within the 1 MiB browser limit; two 360-day
saves fit comfortably.

**Download CSV** saves `tank-comparison.csv` with one row per chart point and
side, ordered by hour and then side. The columns are `hour` and `day` since
day 0, `side` (`A` or `B`), `tan_mg_n_per_l`, `nitrite_mg_n_per_l`,
`nitrate_mg_n_per_l`, `do_mg_per_l`, `ph`, `water_temperature_c`,
`total_shrimp_count`, `adults_count`, `sub_adults_count`, `juveniles_count`,
`plants_g` and `algae_g`. Rows follow the bounded chart history, which gets
coarser as the comparison ages.

## Keyboard, screen readers and text size

Every control is a native button, field or switch with a name, in reading order.
Space pauses and goes on, unless another button has the focus, and Escape closes
the sheet or leaves the close-up. With the tank focused, the arrow keys look
around, **+** and **-** zoom and **0** resets the view. The tank has a text description that follows the simulation,
and results of care, saves and errors are announced through live regions.

The page uses the browser's own text size. Up to twice the usual size everything
stays reachable; on very small screens the page then scrolls over the tank.

## Source layout

| Part | Where |
|---|---|
| Rules, texts, ranges, saves and comparison | `crates/tank_web/src/`; `app.rs` takes commands as JSON and returns what to show |
| Page | `crates/tank_web/www/index.html`, `page.css` and `page/` |
| Drawing | `crates/tank_web/www/tank/`; `tank.js` takes one scene at a time |
| Third-party files | `crates/tank_web/www/vendor/`: three.js 0.180.0 (MIT) and Instrument Sans (OFL 1.1), each with its licence |

The page is plain HTML, CSS and JavaScript modules without a bundler.
`build.sh` copies `www/` beside the compiled engine. Nothing loads from another
host.

### How the page opens

- `index.html` names every module in a `modulepreload` link, so that none waits
  for the module that asks for it. A new module needs its link; the `phone`
  journey compares the links with the imports in the files.
- The engine is the largest file and is asked for once the modules of the page
  are there. `build.sh` compiles it with the `web` profile of `Cargo.toml`, for
  size. A year of a tank takes some 45% more instructions than with `release`, and
  60% more before the browser has optimized the engine. Once it has, the
  year takes some 0.1 s on a laptop at best. The download is 96 kB smaller with Brotli.
- While the engine loads, `TankView.ahead` builds the world of the tank that
  setup opens with and draws it once, unseen, so that its shaders are ready. It
  works in pieces and leaves the page free in between. The first picture still
  waits for the engine's scene, with every plant and shrimp in place. `FIRST` in
  `page/start.js` holds the measures of that tank and has to agree with the
  engine's; the `phone` journey fails if the world is built twice. A person who
  picks another tank first gets that one built then.
- An engine that is there within a quarter of a second, as from a full cache,
  shows setup, and is ready for a press, before the drawing takes the main thread.

Files carry no version in their names and the page does not check that they
belong together. That is left to HTTP: GitHub Pages lets a browser keep a file for ten
minutes and then has it ask whether the file changed. For up to ten minutes after
an update a browser can therefore join files of two versions, and a reload after
that puts it right.

A content policy in `index.html` lets the page load and run only files of its own site, and
pictures that the page makes itself. It names the import map, the one script in the page itself, by its hash. `build.sh`
stops when the hash is not that of the map, and says which one is.

## Browser smoke test

Build the release bundle first, then run from the repository root with Chromium
and Node.js from nixpkgs.

```sh
nix shell --inputs-from . nixpkgs#chromium nixpkgs#nodejs \
    -c node crates/tank_web/smoke.mjs /path/to/screenshots
```

It serves the bundle over loopback and drives it with real mouse, touch and key
events at 1440×860, 1100×700, 915×412, 412×915, 360×780, 360×740 and 844×390.
Each journey runs in its own browser: a single tank through every care action,
save and chart; the player buttons at four sizes and care in real time; setup
options, looks and the close-up on a phone; a minute of shrimp on the move; a comparison on a phone held
sideways; reduced motion; the keyboard alone; the note about stems in very soft
water; and the faults listed under
[Build and run locally](#build-and-run-locally). A tap fails when something
covers the control, a screen fails when it scrolls sideways, its parts overlap or
a control is under 44 px, and every journey fails on console errors.

Pass journey names to run only those. `--gpu` uses the graphics card through
Vulkan and the full picture instead of software rendering.

## GitHub Pages

The **Browser bundle** CI job builds the release files on pull requests.
To publish, set **Settings → Pages → Source** to **GitHub Actions** and
manually run **Deploy browser to Pages** from the Actions tab. The workflow
uploads the same `dist/` directory and deploys it to the repository's Pages
site at `/tank-simulation/`. The bundle uses relative asset URLs so it also
works at the local server's root.
