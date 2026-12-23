use cantrip_api::*;
use cantrip_mechanics::{effects, mana::enters_tapped, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::B), "{T}: Add {B}."),
        triggered(
            THIS_ENTERS,
            effects::may_put_first_target_on_top_of_library,
            "When this land enters, you may put target creature card from your graveyard on top of your library.",
        )
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    enters: Some(enters_tapped),
    ..oracle::MORTUARY_MIRE
};
