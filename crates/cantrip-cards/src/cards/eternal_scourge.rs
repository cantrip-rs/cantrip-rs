use cantrip_api::*;
use cantrip_mechanics::cast_from_your_graveyard::this_card_by_its_owner;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "You may cast this card from exile" (CR 113.6e, 601.3): a static ability that functions while the card is in exile, its
    // own permission there, for its owner, its mana cost and its usual timing (the ruling).
    exile_casts: &[ExileCast {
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
    }],
    abilities: &[triggered(
        triggers::THIS_BECOMES_THE_TARGET_OF_AN_OPPONENTS_SPELL_OR_ABILITY,
        effects::exile_this,
        "When this creature becomes the target of a spell or ability an opponent controls, exile this creature.",
    )],
    ..oracle::ETERNAL_SCOURGE
};
