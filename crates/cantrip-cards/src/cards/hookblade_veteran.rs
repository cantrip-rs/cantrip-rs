use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
        Layer::Ability,
        statics::itself_during_your_turn,
        statics::have_flying,
        "During your turn, this creature has flying. (It can't be blocked except by creatures with flying or reach.)",
    ),
    ],
    ..oracle::HOOKBLADE_VETERAN
};
