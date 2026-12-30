# Touch Mode: Tap to Interact — interaction manifest

This document maps every Beta 1.7.3 world interaction to the **Touch Mode: Tap
to Interact** controls added to the Android/web touch client. Tap to Interact
is the default from r11 onward; **Crosshair** remains selectable and keeps the
classic Mine/Use buttons and centre pick.

All commands sent are the ordinary Beta 1.7.3 packets used by a mouse and the
classic Mine/Use buttons (`Use`, `Dig`, `UseEntity`). No server plugin or
Oxide-only protocol is involved, so a vanilla Beta 1.7.3 multiplayer server
sees normal clicks, normal reach and normal attack timing.

## Gesture map

| Gesture | Result |
| --- | --- |
| One finger in the bottom-left **Walk Zone** | Movement stick, centred where the finger lands. |
| Drag outside the Walk Zone (or inside it while another finger is already walking) | Look around. |
| Drag with a finger that is holding an attack | Look around **without** releasing the held attack. |
| Tap a block (release before 240 ms, movement <= 10 CSS px) | Right-click use/place on the tapped face at release. |
| Hold a block (still down at 240 ms) | Left-click mining starts on that block. |
| Tap an attackable mob or player | Left-click attack at touch-down. |
| Hold a mob or player | Attack repeats at the normal 5-tick (4 hits/s) rhythm. |
| Tap a mob/vehicle that matches the held item | Right-click use on that entity (see the entity table). |
| Tap empty air with a right-click item | Sends the normal air `Use` (see the air-item table). |
| Tap empty air with a tool, block or empty hand | Nothing; dragging still looks around. |
| Tap buttons, hotbar, menus or containers | Unchanged; they keep priority over the world. |

The tap ceiling is 240 ms and the movement slop is 10 CSS px, matching the
Bedrock-style touch thresholds (Eaglercraft's `bedrock-touch-ui` uses
`tapMs: 230`/`holdMs: 240`). Buttons, storage screens, chat and the item
browser still take their touches first.

## Walk Zone

The stick starts only inside a bottom-left rectangle instead of the whole left
half of the screen, leaving the upper-left and the entire right side free for
world taps and looking.

- Default: **40% wide x 50% high**, anchored bottom-left.
- **Options -> Touch**: two sliders, **Walk Zone Width** (20% to 50%) and
  **Walk Zone Height** (35% to 100%).
- **Change Layout -> Walk Zone**: the same rectangle is drawn with a right
  edge grip (width) and a top edge grip (height). Drag either to resize.
- **Reset** restores both the control positions and the default zone.
- Setting 50% wide x 100% high reproduces the old left-half walking area.
- The zone applies in both Crosshair and Tap modes; the default is deliberately
  conservative for a phone held in landscape.

## Block interactions (Beta 1.7.3)

**Tap** always sends a right-click at the touched face, which is what the
vanilla client does. **Hold** always sends left-click mining. No tap breaks a
block by itself.

| Situation | Tap | Hold |
| --- | --- | --- |
| Door, trapdoor, fence gate | Open/close or toggle | Break |
| Chest, furnace, crafting table, dispenser | Open/activate | Break |
| Lever, button | Toggle/press | Break |
| Jukebox | Play record (or stop with empty hand) | Break |
| Bed, cake, repeater, note block | Use/eat/toggle/play | Break |
| Dirt/grass with a hoe | Till (right-click use) | Break |
| Farmland with seeds | Plant the crop on the tapped top face | Break the farmland |
| Mature wheat/crops with empty hand | Nothing (taps never break blocks) | Harvest/break the crop |
| Wheat/crops with seeds or bonemeal | Uses the normal item-on-block rule | Break |
| Logs, leaves, glass, ores, stone, etc. | Use item/block rule (normally no effect) | Mine with the held tool |
| Grass/flowers/saplings with bonemeal | Grow | Break |
| Flint and steel | Light the tapped face | Break |
| Rail/minecart/boat with the matching item | Normal item-use placement | Break |
| Redstone ore | Lights briefly, then uses the held item | Mine (drops dust) |
| Snow layer, slabs, torches, etc. | Right-click use/place | Mine |

Interactive blocks keep vanilla priority: tapping a door with a block or a
bow still opens the door; tapping a non-interactive block with a block places
on that face. Seeds only plant on the top face of farmland, matching
`ItemSeeds`; tapping the side or a wheat plant does not consume them.
Harvesting wheat/farmland is a hold, as in vanilla Bedrock's tap-to-interact
mode (add-ons that make taps harvest crops exist because the base game does
not do that).

## Entity interactions

Beta 1.7.3 has only a few right-clicks on entities. Tapping an entity with the
matching item performs the vanilla right-click use instead of punching it:

| Entity | Held item | Tap result |
| --- | --- | --- |
| Boat | anything | Board (right-click use) |
| Minecart, chest minecart, furnace minecart | anything | Ride/open |
| Cow / mooshroom | empty bucket (325) | Milk |
| Sheep | shears (359) | Shear (drops wool, wears shears) |
| Sheep (unshorn) | dye (351) | Dye wool |
| Wolf | bone (352) | Tame / feed |
| Wolf | raw or cooked pork (319/320) | Heal |
| Pig | saddle (329), or an already-saddled pig | Saddle / mount |
| Anything else | sword, tool, empty hand, other item | Normal left-click attack |

A use tap acts on touch-down and leaves the finger as a look drag, so moving
after milking/shearing/boarding does not hit the animal. A bow, snowball, egg
or fishing rod is different: tapping a mob with one of those **fires the item
along the camera view** rather than punching it. Tapping a block while holding
one of those still sends the normal right-click (and an interactive block such
as a door still wins over the item, matching vanilla's block-over-item rule).

Bedrock's mobile UI often makes players *hold* on sheep/cows with shears or a
bucket (see the feedback report linked below). A tap is the direct equivalent
of the desktop right-click and is less work on a touch screen; it is a
deliberate small improvement over Bedrock's hold-to-shear behaviour.

## Right-click items used in empty air

Tapping empty air with any of these sends the ordinary `Use(None)` packet, so
there is no lost behaviour from removing the Use button. Tools and blocks do
not send an air use.

| Items | Air tap result |
| --- | --- |
| Bow (261) | Fires an arrow (Beta 1.7.3's bow is instant, not charge-up) |
| Snowball (332), egg (344) | Throw |
| Fishing rod (346) | Cast or reel |
| Boat (333) | Launch |
| Bucket / water / lava bucket (325-327), milk bucket (335) | Normal bucket ray |
| Foods (260, 282, 297, 319, 320, 322, 349, 350, 357) | Eat/heal |

For these items the vanilla server computes the use ray from the player's eye
and **look direction**, not from the tapped pixel. Tap mode therefore keeps
the centre crosshair visible while one of the view-ray items is held (bow,
snowball, egg, fishing rod, buckets, boat), and hides it again for direct
pointer items. This is the one place where finger position cannot choose the
target on a vanilla server.

## Mining and combat while looking around

Mining and held attacks now behave like holding the desktop left mouse button:

1. Touch-down on a block starts a 240 ms dwell. Releasing earlier is a tap;
   staying down starts mining on the touched block.
2. Touch-down on a mob/player starts the attack immediately.
3. Once holding, any finger movement pans the camera **immediately** (no slop
   or dead zone after the hold begins) and keeps the attack held. The target
   is always the block/entity under the finger's current screen point: sliding
   the thumb from one block to another switches mining to the new block right
   away, stopping the old one and starting its damage from zero. Sliding over
   air stops the attack until the thumb reaches a target again. The same ray,
   4-block/3-block reach and entity assist rules apply as for a tap.
4. When the block breaks while the finger stays on it, the same ray may select
   the next block behind it; moving the finger over another block does the
   same switch immediately. The controller's normal post-break cooldown
   applies.
5. Lifting the finger releases the attack. The 10 px slop applies only before
   the hold begins, to tell a pending tap from a look drag; a pending tap
   dragged before 240 ms becomes a look drag, applying the movement from the
   press point, and sends no command.

This replaces the r9 behaviour where any finger movement cancelled mining, and
the r10 behaviour where the originally touched block stayed selected even
after the finger moved over a different block.

## Picking, assist and reach

- **Blocks** use the exact camera ray through the finger's screen pixel,
  starting at the first-person render origin (`eye - 0.1 * forward`) so the
  ray lines up with what is drawn. Reach is the vanilla 4 blocks.
- **Living mobs/players** get a 26 CSS px (~10 mm thumb pad) screen-space
  assist around their projected bounding box, with the vanilla 3-block reach
  and a clear line-of-sight trace to the entity centre. A block hit nearer
  than the mob wins, so tapping soil beside a sheep places/uses the block.
  Dropped items, arrows, paintings, boats and minecarts never steal a ground
  tap; boats/minecarts can still be selected by the exact ray.
- **Held target** is recalculated from the finger's current pixel every frame
  while holding, so the block being mined is always the one the finger is on.
  The old block stops and its damage is discarded when the target switches.

## Multiplayer and protocol compatibility

| Action | Packet / path | Server requirement |
| --- | --- | --- |
| Place/use block, bucket, seeds, hoe, flint, food, projectile | `Packet15Place` via `Command::Use` | None beyond vanilla Beta 1.7.3 |
| Mine block | `Packet14BlockDig` status 0/2 via `Command::Dig` | None beyond vanilla 4-block reach |
| Attack mob/player | `Packet7UseEntity(attack=true)` | None beyond vanilla 3-block reach |
| Milk/shear/dye/tame/saddle/board/open | `Packet7UseEntity(attack=false)` | None; vanilla entity interact |
| Air use (bow, rod, snowball, food, bucket, boat) | `Packet15Place` with no block hit (`Use(None)`) | None; vanilla item right-click |

Reach, attack cooldowns, block-state checks, line-of-sight checks and the
single click per tap are enforced client-side to look like a player holding
the mouse. No server-side look-direction check is involved for block mining;
`Tap` uses the same command path as the old Mine/Use buttons.

## Research notes

- Minecraft Wiki, **Controls § Bedrock Edition § Touch** (read 2026-12-29):
  *Joystick & tap to interact*: "Drag joystick to move. Drag anywhere else to
  look around. Tap and hold blocks to interact with them." Table: *Place
  Block* "tap the desired area"; *Break Block* "Hold finger down on the
  desired block to break"; *Use Block* "tap the desired block"; *Move Camera*
  "Slide/move finger across the screen"; the crosshair-mode *Interact*
  button lists extra entity actions (shear, milk, saddle, feed, dye, etc.).
  It also says: "If both the item held and the faced block interactable, the
  block overrules the item". <https://minecraft.wiki/w/Controls>
- Minecraft Wiki, **Settings § Touch** lists the same four control schemes
  and notes buttons/joystick customisation in settings.
  <https://minecraft.wiki/w/Settings>
- Mojira **MCPE-220353** (fixed): "Player can no longer move the camera while
  using the attack, crouch, jump, and eat buttons on touch devices" — confirms
  holding attack while looking is intended Bedrock behaviour.
  <https://bugs.mojang.com/browse/MCPE/issues/MCPE-220353>
- Mojira **MCPE-221975** (duplicate): describes release 1.21.80 touch controls
  letting players "tap and hold a button (eg mining and moving camera or
  bridging) and still move their view ... by sliding their finger across the
  screen without lifting it".
  <https://bugs.mojang.com/browse/MCPE/issues/MCPE-221975>
- Minecraft feedback, **"Shear and Wheat feeding for cows and sheeps"**:
  "In mobile, bedrock edition, we have to hold to shear and feed the animals,
  unlike in PC, we can just right click 'em."
  <https://feedback.minecraft.net/hc/en-us/community/posts/35383115113613-Shear-and-Wheat-feeding-for-cows-and-sheeps>
- Minecraft Bedrock Wiki, **Bow**: "To use a Bow, The Player must tap and hold
  the screen while having at least one Arrow in their Inventory." Later
  Bedrock bows charge; Beta 1.7.3 bows fire on one right-click, which is what
  this client implements.
  <https://minecraftbedrock-archive.fandom.com/wiki/Bow>
- Existing OxidePE client code was the final authority for Beta 1.7.3 item
  behaviour: `simulation/local_world/clicks.rs` (`use_item`, `use_on_entity`,
  `place`) and `gameplay/placement.rs` define the exact item ids and outcomes
  listed above.
