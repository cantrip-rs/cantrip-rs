use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::C), "{T}: Add {C}.")],
    // "{T}: Add {G} or {W}.", the ability lands you control gain while this card is in your graveyard: the land is its source
    // (CR 113.7), so the colour is chosen as the land's ability is activated.
    delayed: &[mana_ability(TAP, add_one_of(&[Color::Green, Color::White]), "{T}: Add {G} or {W}.")],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_lands,
        statics::grant_delayed_ability,
        "As long as this card is in your graveyard, lands you control have \"{T}: Add {G} or {W}.\"",
    )
    .from(ZoneKind::Graveyard)],
    ..oracle::RIFTSTONE_PORTAL
};
