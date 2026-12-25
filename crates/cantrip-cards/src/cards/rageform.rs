use cantrip_api::*;
use cantrip_mechanics::{attach, manifest, statics, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        manifest::becomes_an_aura_on_a_manifested_card,
        "When this enchantment enters, it becomes an Aura with enchant creature. Manifest the top card of your library and attach this enchantment to it.",
    )],
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, statics::have_double_strike, "Enchanted creature has double strike."),
    ],
    becomes_aura_enchant: Some(targets::CREATURE),
    ..oracle::RAGEFORM
};
