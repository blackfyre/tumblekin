# Spec Delta

## Purpose

Defines what the art sources, colourways, collision outlines and asset records contain, so that every asset is original, traceable and usable in every colourway.

## ADDED Requirements

### Requirement: Asset identity
Every asset SHALL have one unique identifier of the form `group.name`, in lower case with hyphens between words. Its files SHALL be stored under the same group and name. Every asset in the library SHALL be listed in the asset inventory, and every inventory entry SHALL have an asset before the library is called complete.

#### Scenario: Unlisted asset
- **WHEN** a source exists for an identifier that the inventory does not list
- **THEN** the check fails and names the identifier

#### Scenario: Missing asset
- **WHEN** the completeness check runs and an inventory entry has no source
- **THEN** the check fails and names the entry

### Requirement: Self-contained vector sources
Every drawn asset SHALL have a text-based vector source for each frame. A source SHALL NOT contain a script, live text, an embedded bitmap or a reference to another file or address.

#### Scenario: External reference
- **WHEN** a source refers to another file or a network address
- **THEN** the check fails, names the source, and nothing is fetched

#### Scenario: Live text
- **WHEN** a source contains text that would need an installed typeface
- **THEN** the check fails and names the source

### Requirement: Colours by role
A source SHALL name a colour role for every fill and stroke and SHALL NOT contain a colour value. Every colourway SHALL give exactly one value to every role.

#### Scenario: Direct colour
- **WHEN** a source contains a colour value
- **THEN** the check fails and names the source and the value

#### Scenario: Incomplete colourway
- **WHEN** a colourway has no value for one role
- **THEN** the check fails and names the colourway and the role

### Requirement: Origin of colour roles
Every colour role SHALL state either the design-system token that it uses or that it is an extension for this game. An extension SHALL state why the design system does not cover the need.

#### Scenario: Role without an origin
- **WHEN** a role names neither a token nor a reason for an extension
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
- **WHEN** a crate, a catapult part that collides or a walker state has no named outline
- **THEN** the check fails and names the asset
