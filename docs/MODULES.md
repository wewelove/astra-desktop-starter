# Module Map

| Module | Responsibility | Must not own |
|---|---|---|
| app-core | lifecycle, domain events, state | widgets, OS APIs |
| app-config | loading, defaults, validation | runtime UI state |
| app-i18n | locale identifiers and translation boundary | feature business logic |
| app-theme | semantic tokens, theme selection | renderer implementation |
| app-plugin-api | manifest, permissions, protocol contracts | arbitrary plugin execution |
| app-ui-api | UI-neutral adapter contracts | Rune concrete types |
| desktop | dependency wiring and process entry | domain rules |
