use cantrip_api::*;
use cantrip_mechanics::statics::attacks_each_combat_if_able;
use cantrip_mechanics::statics::itself;
use cantrip_mechanics::triggers::annihilator;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        annihilator::<2>("Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of their choice.)"),
    ],
    statics: &[
        static_ability(Layer::Ability, itself, attacks_each_combat_if_able, "This creature attacks each combat if able."),
    ],
    ..oracle::ULAMOGS_CRUSHER
};
