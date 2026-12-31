use cantrip_api::*;
use cantrip_mechanics::cast_from_your_graveyard::{self, this_card_by_its_owner};
use cantrip_oracle as oracle;

/// "You may cast this card from your graveyard or from exile" (CR 113.6e, 601.3): two permissions, each for Squee's own mana
/// cost and only by its owner. The graveyard one is the shared `cast_from_your_graveyard::PERMISSION`; the exile one has the
/// same test (`this_card_by_its_owner`), as Khan, Vengeful Heart's does.
pub static CARD: CardDef = CardDef {
    exile_casts: &[
        cast_from_your_graveyard::PERMISSION,
        ExileCast {
            text: "Cast from exile",
            from: ZoneKind::Exile,
            allows: this_card_by_its_owner,
            additional: Cost::NONE,
            any_type: false,
            any_color: false,
            snow_as_any_color: false,
            lands: false,
            life_for_mana_value: false,
            instead: None,
            spell_replacement: None,
        },
    ],
    ..oracle::SQUEE_THE_IMMORTAL
};
