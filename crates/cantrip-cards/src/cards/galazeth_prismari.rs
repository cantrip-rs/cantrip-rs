use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

// "When Galazeth Prismari enters, create a Treasure token" (CR 603.1, 111.10). The granted mana ability is a mana ability (CR 605.1a)
// whose mana can pay only for an instant or sorcery spell (CR 106.6, 601.2h), as Resonating Lute's lands are given it.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_a_treasure,
        "When Galazeth Prismari enters, create a Treasure token.",
    )],
    delayed: &[mana_ability(
        TAP,
        add_any_color(1).only_for(ManaRestriction::INSTANT_OR_SORCERY_SPELLS),
        "{T}: Add one mana of any color. Spend this mana only to cast an instant or sorcery spell.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_artifacts,
        statics::grant_delayed_ability,
        "Artifacts you control have \"{T}: Add one mana of any color. Spend this mana only to cast an instant or sorcery spell.\"",
    )],
    ..oracle::GALAZETH_PRISMARI
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
