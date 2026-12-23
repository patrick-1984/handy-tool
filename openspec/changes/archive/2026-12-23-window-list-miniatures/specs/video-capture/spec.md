## ADDED Requirements

### Requirement: The window list shows what each window looks like

The window list SHALL show a small picture of each listed window beside its title. These pictures SHALL be shown in the list only, and SHALL neither start a capture nor delay the list.

#### Scenario: Each line has a small picture of its window

<!-- rule: VCAP-038 -->

- **WHEN** the window list is opened
- **THEN** The titles are there at once, and beside each one a small picture of that window appears, from the top of the list down, also of a window that others cover.
- **NEVER** A small picture shows another window than the one its line names, or a yellow border appears before a window was picked.

#### Scenario: A window without a picture can still be chosen

<!-- rule: VCAP-039 -->

- **WHEN** a listed window is minimised, its program does not answer for 1.5 seconds, or its program keeps it out of pictures
- **THEN** Its line shows a symbol instead, the other lines get their pictures, and the window can be chosen as if there were none.
- **NEVER** A program that hangs keeps the list from opening or the other pictures from coming.

#### Scenario: The small pictures are gone with the list

<!-- rule: VCAP-040 -->

- **WHEN** the window list is closed, refreshed or left for a preview
- **THEN** No more pictures are made, and those of the list are dropped.
- **NEVER** A small picture is written to disk or to the log, becomes a picture of the take, or is sent to a model.
