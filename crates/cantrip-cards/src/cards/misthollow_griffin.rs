use cantrip_api::*;
use cantrip_mechanics::cast_from_your_graveyard::this_card_by_its_owner;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "You may cast this card from exile" (CR 113.6e, 601.3): a static ability that functions while the Griffin is in exile, so it
    // is its own permission there, for its owner and for its mana cost. Flying comes from the content JSON (CR 702.9).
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
    ..oracle::MISTHOLLOW_GRIFFIN
};
