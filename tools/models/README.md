<!-- SPDX-License-Identifier: Apache-2.0 -->
# Models

Everything seen in the 3D world is made by these Python scripts. They run inside Blender without a window and
write to `generated/models`, which is not part of the repository.

| Script | Makes |
| --- | --- |
| `harbour.py` | `harbour.glb` (what stands still, and the water), `harbour-parts.glb` (what moves or comes back), `harbour-light.png` and `harbour-lamps.png` |
| `cafe.py`, `house.py`, `townhall.py`, `market.py`, `station.py`, `school.py`, `island.py` | The same four files for each of these places. What comes back or moves is listed in `places/NAME.toml` |
| `place.py` | Runs the scripts of those places: light, files, the empty nodes for people, things and cameras, previews |
| `town.py`, `rooms.py` | What places share: walls, windows, roofs and pots; furniture and small things of rooms |
| `stalls.py` | What the open-air places share: tables, cloth, paving, fruit, fish, plants, signs, small animals, water |
| `people.py` | One `.glb` for each person, with bones, faces and clips |
| `harbour_parts.py` | Used by `harbour.py`: boat, tram, signs, lamps, bottle, crab and the water |
| `kit.py` | Shapes, paint, charts for the light map, baking and the `.glb` writer for places |
| `puppet.py` | The same for people |
| `things.py` | `things-1.glb` to `things-8.glb`: every word that can be picked up, one file for a chapter, one node for a word. `pieces.glb`: what the exercises need beside them |
| `badges.py` | The badges: `signs/badge-*.png`, and `signs/quay-tiles.png`, the same ones small and cut into stone. `glaze.py` paints them |
| `things_*.py` | Used by `things.py`: the shapes they have in common, the things by theme, and `things_thin.py`, which takes away triangles nobody would miss |
| `pieces.py` | The 24 pieces in which a place gets its colours back, one for each stage: names, numbers and the drawing data of `draft=FILE`. Which name belongs to which piece is in `places/NAME.toml` |
| `signs.py`, `signs_table.py` | `generated/signs/NAME.png`: the 24 pieces of a place as small pictures for the page of the way, 6 across and 4 down, 144 points a side, piece 1 at the top left. Not in `generated/models`, where every picture is packed as a light map |
| `lean.py` | Used by `harbour.py` and `people.py`: merges points where place, paint and light map stay the same to the eye, and joins what always moves together. The light maps still fit |
| `look.py` | Bakes the light and draws previews |

Shapes and colours come from fixed random seeds, so the same scripts give the same models.

## Running them

Any image with Blender 4.0 and its NumPy will do. On Ubuntu 24.04:

```dockerfile
FROM ubuntu:24.04
RUN apt-get update && apt-get install -y --no-install-recommends blender python3-numpy python3-pil
```

```sh
docker build -t models - < Dockerfile
docker run --rm -u "$(id -u):$(id -g)" -e HOME=/tmp -v "$PWD:/src" -w /src models \
    blender -b --factory-startup -P tools/models/harbour.py -- samples=128
```

Use `tools/models/people.py -- lia` for a person. `lia-school`, `rosa-home`, `marta-home` and
`teo-stage` are the same people in other clothes, with the same bones, shapes and clips.
Options of `harbour.py`, each as `name=value`:

| Option | Meaning |
| --- | --- |
| `out` | Folder for the results, `generated/models` if left out |
| `samples` | Light paths for each point of the light maps. 8 is enough to judge a shape, 128 for the game |
| `size` | Width of the day map, 2048 if left out. The lamp map is half as wide. 1024 is enough for a trial |
| `rays` | Rays for each corner to find how open it is |
| `light=none` | Keeps the light maps that are there. Only right when nothing that stands still has changed |
| `view` | Previews to draw, such as `tall,wide,grey-tall,evening-wide,film-tall` |

A preview does no more than paint times light. `grey-` shows the place before it is restored, `evening-` by
its lamps and `film-` with full light by Cycles. The cameras are in `VIEWS` in `look.py`.

The small pictures need no Blender, only what a script of a place leaves with `draft=`:

```sh
blender -b --factory-startup -P tools/models/cafe.py -- draft=/tmp/cafe.npz
python3 tools/models/signs.py cafe draft=/tmp/cafe.npz
```

## Empty nodes in `NAME-parts.glb`

They tell the game where things belong. `-Z` is where somebody or something that stands there looks. People and
things are made looking along `+Z`, so turn them by half a circle after the turn of the node.

| Node | Meaning |
| --- | --- |
| `spot-a`, `spot-b` | Where the one who speaks and a second person stand |
| `slot-1` to `slot-8`, `tray` | Places on the table: 1 to 4 in the row behind, 5 to 8 before it, then the tray |
| `find-1` to `find-10` | Where things hide in plain sight; the extra `size` says how large, in metres, they are shown |
| `shade-1`, `shade-2` and so on | The feet of each of several things in one mesh, such as `flock`; the scale is how wide and deep its soft shade is |
| `shot-wide`, `shot-talk`, `shot-table` | What a camera looks at, with the extras `away`, `yaw` and `pitch` (metres, radians). With `-wide` at the end for wide screens |

While a place is made, every `find` that one of the two screens would not show whole is printed.

## What a model carries

Metres, Y up, a grown person about 1.6 tall. One material serves for everything; the corners say the rest.

| Attribute | Meaning |
| --- | --- |
| `COLOR_0` rgb | Paint in linear light, with its brush marks, worn edges and dark corners |
| `COLOR_0` a | How open the point is to the sky, 1 for fully open. For things without a light map |
| `TEXCOORD_0` x | Kind of surface: 0 clay, 0.25 painted wood, 0.5 glaze, 0.75 glass or wet, 1 metal. Less twice the number of the piece it belongs to, where a place has pieces |
| `TEXCOORD_0` y | How much it glows when its lamp is on, 0 to 1 |
| `TEXCOORD_1` | Place in the light maps. Only on what stands still |

`TEXCOORD_0` must stay a float, in the files, in the packages for phones and on the graphics card. With the number of the
piece its first value goes down to -48, so a format from 0 to 1 or from -1 to 1 would lose both number and surface.
Rounding is harmless: a number changes only if the value is off by 0.5.

The mesh `water` uses `COLOR_0` in its own way: red is depth, green is nearness to a shore or wall, blue is
the light left by the shade of hut, boat, quay and jetty.

Both light maps hold light without paint, in 8 bits as `sqrt(light / 4)`: square the value and multiply by 4.
The day map has the sun and the sky, the lamp map only the lamps, in their warm colour. Fine relief such as wood
grain, cobbles and finger marks is not in the meshes but in this light.

The sun stands at `(-0.55, 0.62, 0.56)`, the same for every place. A node of `harbour-parts.glb` has its origin
where the thing turns or stands. The bottle has cork, letter and tag in one mesh and its glass in a node
below it. A word called water has its shape in a node inside, because every node of that name is painted as the sea.

Faces that none of the points in `EYES` in `harbour.py` can see still throw shadows but are left out of the
file. Add points there before a camera goes somewhere new, then bake again.
