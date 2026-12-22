use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{U}").and(TAP), effects::loot, "{U}, {T}: Draw a card, then discard a card."),
        triggered(triggers::NONCREATURE_SPELL_YOU_CAST, effects::untap_self, "Whenever you cast a noncreature spell, untap this creature."),
    ],
    ..oracle::ZEPHYR_SCRIBE
};
