# Arpad

Arpad is a bridge between hardware control surfaces and recording equipment, especially the Reaper DAW. Arpad communicates with the DAW via a custom OSC (Open Sound Control) protocol, which we have implemented as a [Reaper extension](https://github.com/jdginn/reaper-arpad). (Note: this OSC protocol is different than the default Reaper OSC protocol, which Arpad does not support). Arpad also communicates downstream to hardware control surfaces via MIDI. Generally these surfaces are based on the [Mackie Control Protocol](https://github.com/NicoG60/TouchMCU/blob/main/doc/mackie_control_protocol.md#special-ascii-table-for-assignment-&-timecode-display) (MCU), although like most modern implementations, Arpad supports additional functionality beyond the original MCU specification unique to the various surfaces.

Arpad is designed as a many-to-many bridge, meaning it can connect upstream to one or more DAWs, audio interfaces implementing control via OSC, http, or MIDI, or other equipment and downstream to one or more hardware control surfaces.

## Why Arpad?

We developed Arpad to enable a recording workflow inspired by the workflow on a large-format analog desk. At a philosophical level, we believe that touching faders produces better music faster than using a mouse. We also believe turning knobs creates better-sounding music than staring at a screen, since visual stimulus can make it easy to make decisions based on what one sees, rather than what one hears. It is our belief that the biggest part of the "large format sound" is about workflow -- more than how the desk affects the audio feeding through it. This distinction is more pronounced now that plugins do such a good job of emulating the sound of various analog equipment.

Ideally, Arpad allows the engineer to run a session or mix a song almost entirely from the control surface, only occasionally needing to touch the computer.

One of the attractive aspects of analog desks is that they provide hands-on control of both the recording and mixing process at the same time. Those who have run a session on an analog desk might be familiar with the workflow of putting incoming tracks on the leftmost channels and handling playback of recorded tracks on the right side. This can be a tricky workflow to implement (with zero latency) in a DAW, since the best way to achieve zero latency is to directly control the audio interface. Thus, we wanted to make sure that our solution can seamlessly control both the DAW, the audio interface(s), and any number of other connected devices. Many modern interfaces include an internal near-zero-latency mixer with various effects that can be applied to incoming audio. By using these features, we get most of what a console would provide on the input channel without needing to route the audio through the DAW and incurring corresponding latency.

Similarly, a large format console gives hands-on, immediate control of monitoring, including both monitoring of input tracks and recorded tracks playing back. We wanted to provide the same workflow.

We also wanted to expose a channel strip available at arms-reach, exposing the most important functionality needed to craft a good mix.

A major shortcoming of typical MCU implementations is that even if the features are deep, they are not obviously _discoverable_. The classic MCU implementations expose most of the same functionality as Arpad (although not all!), but they typically require memorizing a complex manual to access those features. (Do I need to press shit or alt to get into sends-on-fader? How do I navigate through the plugins on this track? And so on.) Also, typical MCU implementations do not provide rich enough feedback on the state of the project to make it fully possible to work without looking at the screen. (Which plugin am I controlling again? What plugins are available for this track? And so on.) Arpad aims to make all of this functionality discoverable and obvious. Ideally, if you are familiar with using a mixer, you should be able to use _all_ the functionality in Arpad without needing to read or memorize a manual.

## Why not an existing solution?

Most existing control surface implementations for Reaper are designed as a one-to-one or occasionally one-to-many solution. Most of them do not easily support controlling a recording interface _in concert_ with Reaper.

Most existing implementations use some kind of configuration language or DSL. While these are powerful, they can also be limiting. If you need a feature that has not yet been implemented for the framework, you need to write it before you can use it.

Arpad chose to implement everything in pure rust, but with an API that hopefully makes it trivial to implement most of the features that would otherwise be implemented in a configuration language or a DSL. The types and API are designed to be trivial to plumb and configure even using autocomplete, although by implementing in pure rust, there is always the capability to add specialized functionality. The major tradeoff is that Arpad is only really accessible to users with a software background.

## Why Reaper?

Reaper offers deep scripting and extension support. We can compile our own binaries that extend reaper and the API support is rich. We also like Reaper.

Some other DAWs provide good support for scripting and extension, although most do not. To accomplish our goals, we need deep access to the features of the DAW though extension.

## Who is Arpad for?

We made this for ourselves, and we don't currently plan to implement feature requests for others. Arpad is probably only useful for users with a software background. If that's you, please feel free to fork this repo and have at it!

## Etymology of the name

Árpád Híd is the northernmost bridge over the Danube River in Budapest, Hungary, home of Selah recording studio and the team that wrote this software.

## Why implement in rust?

## Project status

This is still a work in progress with many features incomplete. We do not yet provide many more features than legacy MCU implementations, and many traditional MCU features are still missing from Arpad. Everything is subject to change.

## Architecture

## Features

## Supported Targets

### Supported Upstream Targets:

#### [Reaper](https://www.reaper.fm/) DAW using our [custom OSC extension](https://github.com/jdginn/reaper-arpad).

#### MOTU AVB series audio interfaces (828es, 1248, etc.) using the [MOTU HTTP API](https://motu.com/products/software/motu-datastore/).

Some other DAWs that could be worth considering an implementation for in the future:

- Ableton Live (Javascript API, documented)
- Bitwig (Java API, documented)
- FL Studio (Python API)
- Studio One (JavaScript API but no documentation)
- Cubase (MIDI Remote API, Javascript)
- Ardour (Open Source, so anything is possible with enough effort?)

Some other audio interfaces that could be worth considering an implementation for in the future:

- RME interfaces (internal mixer with effects, good OSC support)
- Metric Halo seems to provide good MIDI support, as well as an internal mixer with effects

### Supported Downstream Targets:

#### iCon Pro Audio V1m, V1x - flagship support in Arpad

#### Behringer X32 - partial support (currently broken, but plan to fix)

## Statement on LLM use

Arpad is primarily designed by hand, sometimes in consultation with an LLM. Code was primarily written by hand, although I did frequently use an LLM to remind me of syntax and suggest style improvements.

An LLM was used to generate some of the early test frameworks (although largely superseded by handwritten tests), as well as some of the more arcane macros. A few earlier commits were contributed agentically by GitHub copilot, although as development has progressed we are no longer using agents to write or commit code.

Parts of the code were generated using an autocomplete in-editor. In general, the types and API are designed to make the trivial plumbing obvious enough for an LLM to easily autocomplete. This is by design. Nontrival aspects are handwritten.

Part of the reason a pure rust implementation works well in 2026 (we believe better than a DSL) is because for a good API, most of the plumbing can be autocompleted. Thus, it's not much more onerous to hook up the various architectural building blocks than using a DSL or configuration language would be. Pure rust is also considerably more flexible.

## Code generation

### FX widget layouts

The `fx_layout` tool creates a generated YAML layout per FX and validates both
generated and custom layouts. Widget Rust can be generated from these layouts;
an FX widget mode does not yet consume the resulting banks.

```bash
cargo run -p reaper_fxgen --bin fx_layout -- generate /path/to/fx_dump.yaml
cargo run -p reaper_fxgen --bin fx_layout -- validate /path/to/fx_dump.yaml
```

Add `--widgets 24` to `generate` to use 24 widgets instead of the default 16.
Add `--allow-list /path/to/allow.txt` to `generate` to limit generation and
its validation to the listed FX names, using the same matching rules as
`reaper_fxgen`. Existing layouts for excluded FX are left unchanged. The
source must still have unique names and layout filenames; the standalone
`validate` command checks every FX in the source.
By default, paths are relative to the current working directory:
`src/fx/layouts/generated` and `src/fx/layouts/custom`. Override them with
`--generated-dir` and `--custom-dir`. Generated files are refreshed on each
`generate`; put user-edited layouts in the separate custom directory.
Custom files are optional and are not changed
by generation. Validation requires a generated layout for each source FX,
validates custom layouts when present, and warns about files with no matching
FX in either directory.
Each page reserves its whole rightmost widget for `ReaperBypass` (normal
click), `ReaperWet` (shift turn), and `ReaperDelta` (shift click). The two
REAPER click controls are treated as toggles even if the source doesn't mark
them as such. Missing reserved names produce warnings and leave the affected
slots empty. Duplicate parameter names are rejected because assignments refer
to names; the source generator should make names unique.

Other controls follow source order. Continuous and enum controls
occupy turns; toggles get separate click widgets, without guessed pairings.
Normal slots fill before shift slots; additional pages hold overflow. No
parameters are silently dropped. Display compaction is handled by the widget
display, not this tool.

Each layout stores the source parameters and pages of assignments. Widget
numbers are one-based; `param` is the unique source parameter name, so mappings
do not depend on the ordering of the source table. `name_override` is optional
and only changes the displayed name; by default the source parameter name is
used. For example:

```yaml
widget: 1
param: Makeup
name_override: MakeUp
gesture: normal
ring: from_center
accel: center
```

Gestures are `normal`, `click`, `shift`, and `shift_click`. `ring` accepts
`from_left`, `from_center`, `point`, or `width`; `accel` accepts `left` or
`center`. Both overrides apply only to continuous turns. `name_override`, ring,
and accel are optional. Enum and toggle assignments can also be moved to
another turn or click; continuous clicks are not supported. The reserved
REAPER controls must remain in their designated positions on every page.

Validation warns about changes to the source, unmapped parameters, and
additional pages. It fails on invalid references, changed identities or kinds,
incompatible assignments, duplicate names, and conflicting slots. When
deliberately adopting a changed source, review the custom layout and update its
`source_params` snapshot from the current dump before validating. Since
assignments use unique names, there are no indices to update.

### FX widget Rust

Generate the FX parameter modules and widget banks from the same FX dump and
allow-list, so their module and parameter names agree:

```bash
cargo run -p reaper_fxgen -- /path/to/fx_dump.yaml
cargo run -p reaper_fxgen -- /path/to/fx_dump.yaml --widgets
```

If an allow-list is specified, it must be readable; generation fails rather
than silently including all FX.

Parameter Rust defaults to `src/fx/params`, with generated modules in
`generated/` and optional overrides in `custom/`. Copy a generated module to
the corresponding custom filename and rerun generation to select it in
`mod.rs`; custom modules must expose the same interface used by consumers.
The generator prompts before clearing existing files in `generated/` and
never deletes custom files. `--out-dir` overrides the parameter root.
The existing channel-strip translation adapters live separately in
`src/fx/channel_strip_adapters`.

Discrete choices are assumed to occupy evenly spaced normalized OSC values in
their source index order. Toggle endpoints retain their generated variant
mapping.

The second command generates widgets only; it does not rewrite FX parameter
modules. For each FX it validates the generated layout and any custom layout,
then uses the custom layout if present. Changes to YAML require regenerating
and recompiling. A generated module contains ordinary `Widget` implementations
using `gesture_bindings!` and `upstream_bindings!`; it provides one bank per
page, including empty widget positions. Fields start at zero or the first
discrete choice; callers must populate each page with FX feedback before
relying on its state.

Widget output defaults to `src/fx/widgets`, with `generated/`, optional
`custom/`, and a generated `mod.rs`. Override the root with
`--widget-output-dir`; `--layout-generated-dir` and `--layout-custom-dir`
override the YAML inputs.
To customize Rust handlers, copy a generated module to the matching filename
under `custom/`, edit it, and rerun the widget generator. It leaves custom
modules untouched and selects them in `mod.rs` instead of the generated
versions. A custom module must expose `PAGE_COUNT: usize` and
`create_page(usize) -> Option<Box<dyn PluginWidgetBank>>`. Include the output
directory as a module in the application; its `page_count` and `create_page`
functions select an FX by its exact name. The bank does not implement page
switching. Plugin mode uses the selected track's first FX and its matching
compiled widget bank; an FX with no bank leaves the widget area empty.
From volume/pan mode, press Audio Tracks to enter plugin mode. Flip selects
the shift layer, Bank Left/Right scroll the first layout page, and Global
returns to volume/pan mode. Additional layout pages are not yet accessible.

Generated pages call `bank.push(...)` for assigned widget slots and `bank.skip()`
for empty slots. Replace a `skip()` with a `push(...)` to populate that slot in a
custom Rust module; subsequent slot indices stay unchanged.

Layout filenames use a readable slug of the FX name (for example,
`fx_au_airwindows_consolidated_airwindows.yaml`), without a hash. FX names
which normalize to the same filename are rejected and must be resolved rather
than silently overwriting one another. Keep these directories separate from
the Rust generator's output directory: the existing Rust generator clears
that directory when it runs. The tool warns about layout files for FX no
longer in the source and leaves them untouched.

### OSC routes

To generate osc_routes, run the following command:

```bash
cargo run --package=reaper_oscgen
```
