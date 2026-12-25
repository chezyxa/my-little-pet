# My little pet

A pixel desktop pet for macOS, written in Rust. It walks along the Dock and your windows, changes costumes, builds a house and brings you tea.

> **Fan project.** Made for fun. Not affiliated with, endorsed by, or sponsored by Anthropic or any other brand.
> All names and trademarks belong to their respective owners.

## Install

**[Download My-little-pet.dmg](https://github.com/chezyxa/my-little-pet/releases/latest/download/My-little-pet.dmg)** (Apple silicon, macOS 12 or later; tested only on macOS 27)

1. Open the file and drag **My little pet** onto **Applications**.
2. Open the app. **macOS will block the first launch** and say it could not verify the app. Click **Done**.
3. Go to **System Settings > Privacy & Security**, scroll down to the message about My little pet and click **Open Anyway**.
   This is needed once for each version you download by hand; updates from inside the app do not need it.

Why the warning: the app is not signed with a paid Apple developer certificate, and Apple has not checked it.
By clicking **Open Anyway** you are trusting this project, so do it only if you are comfortable with that.
If not, read the code and build the app yourself; an app built on your own Mac opens without the warning.

The app asks for no permissions such as Accessibility or Screen Recording.

## First launch

An egg appears on the Dock with a lamp beside it. Click the lamp and hold it over the egg: under the warm light the pet hatches in about 40 seconds.
Left alone, it hatches by itself in two and a half minutes. A click on the egg puts the lamp back.

The pet's age is in **Settings > Character**. **Start a New Life…** there turns it back into an egg after you confirm: age, character, house, flower, collection, records and tricks start from nothing.
Settings and costumes stay, and a copy of the old life is kept in the `past lives` folder next to the settings.

## Updates

Once a day the app asks GitHub which version is the latest. If there is a newer one, the pet carries a parcel around and the menu
offers **Update to … and Restart**. Nothing is downloaded until you click it. You can also check by hand or turn the daily check off
in **Settings > About**.

The update is downloaded over HTTPS from the [releases](https://github.com/chezyxa/my-little-pet/releases) of this repository.
Before replacing itself, the app checks that the new copy is undamaged, has the promised version and starts on your Mac.
There is no separate signature by the author, so an update is as trustworthy as this GitHub repository.

## Build from source

You need [Rust](https://rustup.rs). This also works on Intel Macs in theory, but nobody has tried.

```bash
git clone https://github.com/chezyxa/my-little-pet.git
cd my-little-pet
./bundle.sh && open "dist/My little pet.app"
```

`./dmg.sh` builds the DMG.

The pet's icon appears in the menu bar; right-clicking the pet opens the same menu, and the pet stands still while it is open.
For debugging, `PET_LOG=1 cargo run` prints every change of action, and `cargo run -- --sheet sheet.bmp` draws a sprite sheet (`--bits` draws the little scenes).
`PET_DEMO=3 cargo run` plays every little scene in turn, three seconds each, `PET_PLAY=20 cargo run` takes every cursor toy in turn, and `PET_SHOTS=folder cargo run` saves a picture of every settings page.

## Settings

**Settings…** in the menu opens a window with everything in one place: size and activity, outfits with previews, tea timer,
quiet mode, breaks and the sign, the pet's character, its collection of finds, and information about the project.
Changes apply at once. The menu keeps the quick actions.

## Everyday features

- **Tea timer**: the time left is shown next to the menu bar icon; when it is up, the pet flies to your cursor with a cup. Click to say thanks.
- **Sign…**: carries your text (up to 120 characters) until you remove it. The text is stored unencrypted in `settings.txt`.
- **Quiet mode**: the pet goes to sleep in its house and ignores events. It can turn on by itself while any app is listening to the microphone.
- **Activity**, **Sounds** (off by default), **Remind me to take breaks** (yawns after 50 minutes of work), **Launch at login** (macOS 13+).
- Reacts to headphones, browser downloads and the Trash. The yard changes with the seasons.
- **Any Dock**: at the bottom the pet walks on it. A Dock on the left or right is a wall to climb, with a seat on top if there is room. With a side or hidden Dock the flower grows on the floor, and the Trash is dug up where it stands or comes out.
- **Collection**: 84 finds to bring home, see below.

The pet only learns the bare fact: the microphone is busy, sound goes to headphones, a download has finished, how many items are in the Trash. It never gets the sound itself or any file names.

## Play with the cursor

**Play with the cursor** in the menu puts a toy at your cursor; the same item, or three minutes away from the Mac, puts it away.

- **Feather wand**: the pet runs after the feather, crouches and leaps. Tease it for too long and it sulks.
- **Laser dot**: chased along the floor, the Dock and windows, and never caught.
- **Treat**: hold it high and the pet begs, bring it close and it eats. The favourite food depends on its character.
- **Soap bubbles**: quick moves blow bubbles for the pet to pop.
- **Keep the ball up**: touch the ball from below before it drops. The pet heads it too.
- **Teach tricks**: draw a circle, a zigzag or a line up, then stop. Somersault, dance and jump take some practice.

Without any toy: stroke the pet slowly to pet it and quickly to **tickle** it; swing it from side to side and let go for a **somersault**;
click the raised paw for a **high five**; when it **hides** behind a window, the Dock or any edge of the screen, catch it with the cursor as it peeks out, each time from a new place; at night, catch the **falling star**.
The pet offers a high five or hide and seek only now and then, and never while you type or in quiet mode. Records are in **Settings > Character**.

The toys only watch where the cursor is. Clicks still go to whatever is under the toy.

## Little scenes

Besides its usual tricks, the pet has 68 little scenes and picks ones that suit the moment:

- **time of day**: brushes its teeth and flips pancakes in the morning, stargazes and counts sheep at night;
- **season**: sledding and a tree in winter, a kite in spring, a paddling pool in summer, a leaf pile in autumn;
- **your Mac**: runs out of charge when the battery is low, cools off at a fan or puts out a fire under heavy load;
- **app and costume**: drums on a music app's window, a rabbit from the hat for the wizard;
- **games**: while a game or a game launcher is running, it punches a cubic tree, runs an obstacle course over a hot floor, builds a fort in a blink, defuses a box or opens a loot case. These scenes play with familiar mechanics only: no characters, logos or names from other people's games;
- **just the mood**: yo-yo, dominoes, meditation, a robot dance.

Scenes do not repeat until many others have played. **Ask to > Surprise me** picks one that fits right now, a few favourites are in the same menu, and **Play a game** lists the game scenes.

## Character

The pet gradually adapts to its owner: it becomes a night owl or an early bird, a programmer, a music lover, playful,
restless or a homebody, and it learns to trust your hands or grows wary of the cursor. The first changes show after a few days,
and the character settles in about a month. A grudge over being thrown passes quickly: pet it by moving the cursor slowly.
The **Character** page in the settings shows what has formed so far and lets you start over.

## Make a costume without programming

A costume is a text file where one letter is one pixel:

```
name: Cap
author: Your name
color A = #ff8800

[head]
y: -1
....AAAAAAAA......
..AAAAAAAAAAAA....
RRRRRRRRRRRRRRRRRR
```

1. In the pet's menu choose **Costume > Open costumes folder**. It contains examples and a guide to every setting
   (also here: [`examples/costumes/HOW_TO_MAKE_A_COSTUME.txt`](examples/costumes/HOW_TO_MAKE_A_COSTUME.txt)).
2. Draw, then choose **Reload costumes**. Errors appear in the same menu, with line numbers.

To contribute a costume, put the file in `examples/costumes/`, check it and attach a picture to your pull request.
Characters from other people's games and films are not accepted.

```bash
cargo run -- --check examples/costumes/frog.txt
cargo run -- --preview examples/costumes/frog.txt frog.bmp
```

## Collection

The pet brings finds home from 14 places, six from each. All of it is pretend: files are never touched.

| Place | How to get there |
|---|---|
| Pond, Night pond | fishing by day, and between 20:00 and 6:00 |
| Trash | digging in the Trash, wherever the Dock is |
| Mine, Beach, Camp, Workshop, Studio, Post office, Stage, Trail | the pet's scenes on a terminal, browser, calendar, code editor, graphics, mail or chat, and music app, and on Finder; some little scenes lead there too |
| Arcade | game scenes, most often while a game is running |
| Garden | watering the flower, and a few little scenes |
| Playtime | playing with the cursor, see above |

- **Rarity**: every set has two common finds, an uncommon, a rare, an epic and a legendary one (30, 30, 22, 11, 5 and 2 in 100).
- **Lucky place**: a different one every day. It gives finds more often, and rare, epic and legendary ones are twice as likely.
- **Repeats** make the missing finds of that place likelier, so every set can be finished, usually in about 30 finds.
- A place (except fishing and the flower) rests for 10 minutes after a find, and Playtime for 4.
- **Rewards** for the finished house: a lantern at 2 different finds, a bench at 5, a mailbox at 8, a snail at 10, a weathervane at 24, a golden one at 48 and a crown on the roof at 84.

Progress is in **Settings > Collection** and is stored in `home.txt`.

## Privacy

The only network use is updates: a request to github.com once a day (it can be turned off) and the download you agree to. GitHub sees your IP address, as with any visit; nothing about you, the Mac or the pet is sent.

The pet sees window frames and which app they belong to, the name of the active app, whether a running app is a game (from its App Store category),
the number of key presses (never the keys themselves), battery charge and system load.
It asks for no macOS permissions such as Accessibility or Screen Recording: window titles and contents are out of its reach.
The character is stored in `character.txt` next to the settings: just the traits, the number of days together and the current day's
totals (hours and counts). It holds no activity log, app names or event times, and the file is never sent anywhere.

## Project layout

| File | Contents |
| --- | --- |
| `src/pet.rs` | behaviour, physics, particles; independent of macOS |
| `src/pet/extras.rs`, `src/art/extras.rs` | activity level, reactions to Mac events, and their art |
| `src/places.rs`, `src/art/places.rs` | which app counts as which place (mine, wave, stage, camp) and the art for those scenes |
| `src/bits.rs`, `src/art/bits.rs`, `src/art/games.rs` | the 68 little scenes: when each one fits, and their art |
| `src/character.rs` | character that grows out of the owner's habits |
| `src/world.rs` | screens, the Dock and visible window edges as platforms |
| `src/art.rs` | body, poses, costumes, accessories, props |
| `src/canvas.rs` | pixel canvas and palette |
| `src/home.rs`, `src/finds.rs` | house, flower and collection; stored in `home.txt` next to the settings |
| `src/pet/chores.rs`, `src/art/yard.rs`, `src/app/yard.rs` | household chores, their art and windows |
| `src/pet/play.rs`, `src/art/play.rs`, `src/app/toys.rs` | games with the cursor, their art and windows |
| `src/egg.rs`, `src/art/egg.rs`, `src/app/hatch.rs` | the egg of the first launch and the app icon |
| `src/snail.rs` | the snail |
| `src/aide.rs`, `src/app/helper.rs` | quiet mode, tea timer, breaks and sign: logic and windows |
| `src/app/prefs.rs` | the settings window |
| `src/update.rs` | updates from GitHub Releases |
| `src/sound.rs`, `src/autostart.rs` | synthesised sounds and launch at login |
| `src/sys.rs` | polling macOS (FFI) |
| `src/app.rs` | transparent windows, menu, mouse, main loop |
| `src/skins.rs` | costumes from text files: parsing, checking, drawing |
| `src/skins_menu.rs`, `src/skins_cli.rs` | their menu and the `--check` and `--preview` commands |
| `src/config.rs` | settings in `~/Library/Application Support/My little pet` |

To give a new app a scene, add its bundle ID to the `APPS` table in `places.rs`.

To add a built-in costume, add a variant to `Costume` in `pet.rs` and a branch to `costume()` in `art.rs`. It appears in the menu by itself.

## License

[MIT](LICENSE)
