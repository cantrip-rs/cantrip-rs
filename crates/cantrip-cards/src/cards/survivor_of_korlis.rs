use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "{1}{W}, Exile this card from your graveyard: Scry 2" (CR 701.22a, 602.2): the ability works from the graveyard.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{W}").and(EXILE_THIS), effects::scry_two, "{1}{W}, Exile this card from your graveyard: Scry 2.").from(ZoneKind::Graveyard)],
    ..oracle::SURVIVOR_OF_KORLIS
};
