# Pictures on the home page

There are two sets: the hero slideshow at the top, and the carousel under it. Both are made by `shots.sh` from PNG files.

## Convert

    sh site/shots.sh <folder-of-pngs>

Needs ImageMagick (`magick` or `convert`, with WebP). Name the PNGs after the slots below. A missing PNG is skipped. The script also sets the `?v=` of each picture in `index.html` and `hero.js` from a checksum of the new file, so a replaced picture is never served from cache. Run it again after any new shooting run and commit the result. No other step is needed for the carousel.

For the hero, the script also writes the slide list for you: the `SLIDES` array in `hero.js` and the first slide in `index.html`, between the `hero:start` and `hero:end` marker comments. Put the alt text of each picture in `hero-NN.txt` beside `hero-NN.png`, one sentence. Nothing is edited by hand. Do not edit between the markers.

## Hero slideshow

Without a `hero-NN.png` the hero is the plain dark background. One slide is shown still. Two or more cross-fade and drift by themselves. A visitor who asks for reduced motion sees the first slide only, still.

Files: `hero/NN-960.webp`, `hero/NN-960.jpg`, `hero/NN-1920.webp`, `hero/NN-1920.jpg`. Source: `hero-NN.png`, 1920 wide. The page picks the variant by screen width. With a narrower source, the 1920 files are copies of the 960 ones, so nothing points at a missing file.

The game draws 645x270 and shows each pixel four times larger. Keep that grid: cut the source from a screenshot at offsets that are multiples of 4, and do not resize it. A 1920 source is then stored as it is, and the 960 variant is an exact half, so every edge stays sharp.

Encoding: quality 78 at 1920 and 88 at 960, metadata stripped, JPEG progressive, WebP method 6. Current weights: slide 1 is 47 KB (WebP) and 73 KB (JPEG) at 960, 65 KB and 148 KB at 1920. A visitor downloads one variant per slide, in WebP almost everywhere, and only the slides actually shown. Expect 40 to 100 KB per slide, so a full show of 16 costs about 1 MB in a visit that lets it run to the end. All files of 16 slides on disk: about 2 to 4 MB.

The title and the text sit on the left and in the lower half. Keep the left third calm: sky, ground or dark space, no HUD, no ship nose, no bright cloud edge there. Put the subject in the right two thirds. Avoid a frame that is mostly white. The page darkens every slide, lightly at the top and almost to black at the bottom. The darkening is set for the dusk pictures of 0.14: measured on slide 1, the text is above 5:1 and the title above 2.7:1 on the sun itself. Measure again before adding a bright slide.

The three slides of 0.14 come from the owner's screenshots of 2026-11-22 (2580x1080). Each is a 1920 wide cut that starts 24 px down, which leaves the HUD line at the top edge out.

| Slot | Source | Cut | Shows |
| --- | --- | --- | --- |
| 1 | `hero-01.png` | `14.14.23`, 1920x1056 at +228+24 | The robot from behind on a dune, under the low sun, the companion to its right |
| 2 | `hero-02.png` | `14.18.18`, 1920x992 at +336+24 | The ship's nose from the cockpit over the sea at sunset. The cut ends above the dashboard text |
| 3 | `hero-03.png` | `14.14.13`, 1920x1056 at +180+24 | The robot and the companion on the dune, a ridge to the left |

To add a slide, convert `hero-04.png` and so on, up to 16. Slide 1 is also the picture of the link preview: after changing it, run `python3 site/tools/og.py` and raise `og.png?v=` in the three HTML files.

Slide 1 is also the backdrop of every page: `style.css` draws `hero/01-960.webp` blurred under a `--SCRIM` of 78 percent, as the game blurs and darkens itself behind a menu. The glass panels and their text contrast are set for that backdrop. Before a bright slide 1 goes live, check that secondary text on a card keeps 4.5:1 over the brightest part of the blurred picture. The script sets the `?v=` of that url in `style.css` too.

No HUD in any hero picture. Alt text says what is really in the picture, in one sentence.

## Carousel

Files: `shots/<slot>.webp` and `shots/<slot>.jpg`, 1280x720, quality 78. Source: `<slot>.png`, 1280x720, HUD allowed. Current weight: 369 KB of WebP and 562 KB of JPEG for five slots.

To replace a live picture, name the new PNG after its slot and run the script. Nothing in `index.html` is edited by hand. If the new picture shows something else than the old alt text says, put one sentence in `<slot>.txt` beside the PNG and the script replaces the alt text too. The caption under the picture stays.

The page lists the slots in this order. The first five are live. The last three are pending and are not in `index.html` yet. To add one, convert its PNG, then copy a `figure` block in the `shots` section, with the same file base name, a caption and an alt text.

| Slot | Name | Shows | State |
| --- | --- | --- | --- |
| 1 | `01-home` | Third person at the home base | Live, from 0.11. Replace for 0.14 |
| 2 | `02-ship` | The ship outside | Live, from 0.11. Replace for 0.14 |
| 3 | `03-cockpit` | The cockpit from the seat | Live, from 0.11. Replace for 0.14 |
| 4 | `04-flight` | Flight over the planet | Live, from 0.11. Replace for 0.14 |
| 5 | `05-orbit` | The ship in orbit | Live, from 0.11. Replace for 0.14, with the planet filling more of the frame if you can |
| 6 | `06-herd` | A herd on the home planet | Pending |
| 7 | `07-map` | The map with pins and a course | Pending |
| 8 | `08-together` | Two players, each with a companion | Pending |

The old robot-and-companion close-up was removed because both were redesigned. Add a `characters` slot again once a new shot exists. The compass at the top lost its labels after the live shots were taken, so slots 1 to 4 show the old compass.
