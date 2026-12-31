use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// "{2}{U}, {T}: You may cast an instant or sorcery spell from your hand without paying its mana cost." (CR 602.2, 118.9, 601.2b)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}").and(TAP),
        choose::may_cast_instant_or_sorcery_from_hand_free,
        "{2}{U}, {T}: You may cast an instant or sorcery spell from your hand without paying its mana cost.",
    )],
    ..oracle::OMNISPELL_ADEPT
};
