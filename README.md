# My little pet

A pixel desktop pet for macOS, written in Rust. It walks along the Dock and your windows, changes costumes, builds a house and brings you tea.

> **Fan project.** Made for fun. Not affiliated with, endorsed by, or sponsored by Anthropic or any other brand.
> All names and trademarks belong to their respective owners.

## Getting started

You need macOS and [Rust](https://rustup.rs). Tested on macOS 27 with Apple silicon.

```bash
git clone https://github.com/chezyxa/my-little-pet.git
cd my-little-pet
./bundle.sh && open "dist/My little pet.app"
```

The pet's icon appears in the menu bar; right-clicking the pet opens the same menu.
For debugging, `PET_LOG=1 cargo run` prints every change of action, and `cargo run -- --sheet sheet.bmp` draws a sprite sheet (`--bits` draws the little scenes).
`PET_DEMO=3 cargo run` plays every little scene in turn, three seconds each, and `PET_SHOTS=folder cargo run` saves a picture of every settings page.

## Settings

**Settings…** in the menu opens a window with everything in one place: size and activity, outfits with previews, tea timer,
quiet mode, breaks and the sign, the pet's character, guests, and information about the project.
Changes apply at once. The menu keeps the quick actions.

## Everyday features

- **Tea timer**: the time left is shown next to the menu bar icon; when it is up, the pet flies to your cursor with a cup. Click to say thanks.
- **Sign…**: carries your text (up to 120 characters) until you remove it. The text is stored unencrypted in `settings.txt`.
- **Quiet mode**: the pet goes to sleep in its house and ignores events. It can turn on by itself while any app is listening to the microphone.
- **Activity**, **Sounds** (off by default), **Remind me to take breaks** (yawns after 50 minutes of work), **Launch at login** (macOS 13+).
- Reacts to headphones, browser downloads and the Trash. The yard changes with the seasons, and finds unlock a lantern, a bench, a mailbox and a snail.

The pet only learns the bare fact: the microphone is busy, sound goes to headphones, a download has finished, how many items are in the Trash. It never gets the sound itself or any file names.

## Little scenes

Besides its usual tricks, the pet has 50 little scenes and picks ones that suit the moment:

- **time of day**: brushes its teeth and flips pancakes in the morning, stargazes and counts sheep at night;
- **season**: sledding and a tree in winter, a kite in spring, a paddling pool in summer, a leaf pile in autumn;
- **your Mac**: runs out of charge when the battery is low, cools off at a fan or puts out a fire under heavy load;
- **app and costume**: drums on a music app's window, a rabbit from the hat for the wizard;
- **just the mood**: yo-yo, dominoes, meditation, a robot dance.

Scenes do not repeat until many others have played. **Ask to > Surprise me** picks one that fits right now, and a few favourites are in the same menu.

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

## Guests

You need two Macs on the same local network, both with **Allow guests from the local network** turned on.
**Go visiting** sends the pet to a free neighbour, where the two wave, dance, play ball and may swap costumes.
It returns after a couple of minutes, or sooner with **Call home** or, on the host's side, **See the guest off**.
If the connection is lost, the pet is back home in about 10 seconds. Swapping never changes an outfit you chose by hand.

Guests are off by default, and there is no socket. While they are on, an announcement goes out every 3 seconds (UDP, multicast
`239.255.77.33:47733`, TTL 1). Packets contain only random numbers, including an ID that is new each time you turn guests on,
the version, the costume and accessory, and the state of the visit. As with any network packet, neighbours can see your IP address.

**Traffic is neither encrypted nor signed.** Random visit numbers stop outsiders who cannot see the traffic from interfering,
but not someone listening on the network. Turn guests on only in a network you trust. The worst a foreign packet can do is
bring or take away a drawn pet.

## Privacy

With guests off there is no networking at all. The pet sees window frames and which app they belong to, the name of the active app,
the number of key presses (never the keys themselves), battery charge and system load.
It asks for no macOS permissions such as Accessibility or Screen Recording: window titles and contents are out of its reach.
Local network access is requested only if you turn on guests.
The character is stored in `character.txt` next to the settings: just the traits, the number of days together and the current day's
totals (hours and counts). It holds no activity log, app names or event times, and the file is never sent anywhere.

## Project layout

| File | Contents |
| --- | --- |
| `src/pet.rs` | behaviour, physics, particles; independent of macOS |
| `src/pet/extras.rs`, `src/art/extras.rs` | activity level, reactions to Mac events, and their art |
| `src/places.rs`, `src/art/places.rs` | which app counts as which place (mine, wave, stage, camp) and the art for those scenes |
| `src/bits.rs`, `src/art/bits.rs` | the 50 little scenes: when each one fits, and their art |
| `src/character.rs` | character that grows out of the owner's habits |
| `src/world.rs` | screens, the Dock and visible window edges as platforms |
| `src/art.rs` | body, poses, costumes, accessories, props |
| `src/canvas.rs` | pixel canvas and palette |
| `src/home.rs`, `src/finds.rs` | house, flower and collection; stored in `home.txt` next to the settings |
| `src/pet/chores.rs`, `src/art/yard.rs`, `src/app/yard.rs` | household chores, their art and windows |
| `src/snail.rs` | the snail |
| `src/aide.rs`, `src/app/helper.rs` | quiet mode, tea timer, breaks and sign: logic and windows |
| `src/app/prefs.rs` | the settings window |
| `src/sound.rs`, `src/autostart.rs` | synthesised sounds and launch at login |
| `src/sys.rs` | polling macOS (FFI) |
| `src/app.rs` | transparent windows, menu, mouse, main loop |
| `src/skins.rs` | costumes from text files: parsing, checking, drawing |
| `src/skins_menu.rs`, `src/skins_cli.rs` | their menu and the `--check` and `--preview` commands |
| `src/guests.rs` | visit agreement: a pure state machine with timeouts |
| `src/net.rs` | guest UDP packets and the input filter |
| `src/stage.rs` | the visit scene: leaving, entering, playing together |
| `src/config.rs` | settings in `~/Library/Application Support/My little pet` |

To give a new app a scene, add its bundle ID to the `APPS` table in `places.rs`.

To add a built-in costume, add a variant to `Costume` in `pet.rs` and a branch to `costume()` in `art.rs`. It appears in the menu by itself.

## License

[MIT](LICENSE)
