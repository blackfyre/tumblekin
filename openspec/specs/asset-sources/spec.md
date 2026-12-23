# asset-sources Specification

## Purpose

Defines what the art sources, palette, colourways, collision outlines and asset records contain, so that every asset is original, traceable and usable in every colourway.

## Requirements

### Requirement: Asset identity
Every asset SHALL have one unique identifier of the form `group.name`, in lower case with hyphens between words. Its files SHALL be stored under the same group and name, in the shared folder, in its theme's folder or in its walker set's folder. Every walker set uses the same identifiers for its states. Every asset in the library SHALL be listed in the asset inventory, and every inventory entry SHALL have an asset before the library is called complete.

#### Scenario: Unlisted asset
- **WHEN** a source exists for an identifier that the inventory does not list
- **THEN** the check fails and names the identifier

#### Scenario: Missing asset
- **WHEN** the completeness check runs and an inventory entry has no source
- **THEN** the check fails and names the entry

### Requirement: Indexed pixel sources
Every drawn asset except lettering SHALL have one indexed PNG (colour type 3) for each frame, at one image pixel per art pixel. Lettering SHALL have one PNG with equal cells. The PNG SHALL be the source: no command of the library SHALL overwrite it. Palette number 0 SHALL be transparent. The PNG SHALL NOT contain an embedded colour profile or an animation. The liquid disc and the liquid phase hold amounts, so they SHALL be greyscale PNGs with 8 bits per pixel.

#### Scenario: Full-colour image
- **WHEN** a source stores colours instead of palette numbers
- **THEN** the check fails and names the source, and nothing is converted

#### Scenario: Repainted by a person
- **WHEN** a person changes pixels of one source in a drawing program and saves it with the same palette
- **THEN** the next build uses the changed pixels and changes no source file

#### Scenario: Enlarged source
- **WHEN** a frame is larger than its stated drawing area in art pixels
- **THEN** the check fails and states both sizes

### Requirement: One palette for each theme
All sources of a theme SHALL use that theme's palette, in which every entry belongs to exactly one role. The palette inside each source SHALL equal the theme's reference colourway, in the same order. Shared sources and walker sets SHALL use a reference palette of the reserved numbers only. An asset SHALL use only entries of the roles that its record allows.

#### Scenario: Palette too large
- **WHEN** the roles need 257 entries
- **THEN** the check fails and states the number of entries

#### Scenario: Stray colour
- **WHEN** a pixel uses an entry that has no role, or a role that the record does not allow
- **THEN** the check fails and names the source, the pixel and the entry

#### Scenario: Reordered palette
- **WHEN** a drawing program has changed the order of the palette in a source
- **THEN** the check fails and names the source and the first entry that differs

### Requirement: Cycle ranges
The palette file SHALL state for each cycle its first and last entry, step time from 16 to 60,000 ms, direction, interpolation, and whether time or a named simulation value moves it. A range SHALL have at least 2 entries, all inside the palette and opaque. Ranges SHALL NOT overlap.

#### Scenario: Overlapping ranges
- **WHEN** two ranges share one entry
- **THEN** the check fails and names both ranges and the entry

#### Scenario: Range outside the palette
- **WHEN** a range ends after the last palette entry, or its first entry is not before its last
- **THEN** the check fails and names the range

### Requirement: Colourways swap the palette
A colourway SHALL give one colour to every palette entry. It SHALL NOT change roles, palette numbers, ranges or pixels.

#### Scenario: Incomplete colourway
- **WHEN** a colourway has no colour for one entry
- **THEN** the check fails and names the colourway, the entry and its role

### Requirement: Purpose of colour roles
Every colour role SHALL state in words what it colours. Colours SHALL be chosen for this game. No outside colour system SHALL be required.

#### Scenario: Role without a purpose
- **WHEN** a role has no stated purpose
- **THEN** the check fails and names the role

### Requirement: Asset record
Every asset SHALL have a record that states its author or origin, how it was made, and its licence or that the project's licence decision applies. A reused asset SHALL also state its source path and the SHA-256 hash of the source file.

#### Scenario: Missing record
- **WHEN** an asset has no record or a required field is empty
- **THEN** the check fails and names the asset and the field

#### Scenario: Readable list
- **WHEN** the asset list document differs from the records
- **THEN** the check fails

### Requirement: Permitted origins
The library SHALL contain only original work, or reused work whose recorded licence permits the use. It SHALL NOT contain art that is copied, traced or recoloured from a Lemmings game, or art from a third-party asset pack.

#### Scenario: Reuse without a licence
- **WHEN** a record says that an asset is reused and states no licence
- **THEN** the check fails and names the asset

#### Scenario: Review of originality
- **WHEN** a group of assets is offered for acceptance
- **THEN** its record states that a person or agent compared its silhouettes and colours with this rule, and the date

### Requirement: Collision outlines are separate
The collision outline of every solid asset SHALL be a separate data file in cells. It SHALL NOT be derived from the art. The build SHALL only read it.

#### Scenario: Art changes
- **WHEN** the art of any asset or any colourway changes
- **THEN** every collision outline file is unchanged

#### Scenario: Missing outline
- **WHEN** a crate, the catapult's arm or a walker state has no named outline
- **THEN** the check fails and names the asset
