use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this artifact enters, target opponent loses 1 life and you gain 1 life" (CR 603.2, 115.1): the target is chosen as the
/// trigger goes on the stack, and the life change is the shared one-for-one loss and gain.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::target_player_loses_n_life_you_gain_n::<1>, "When this artifact enters, target opponent loses 1 life and you gain 1 life.")
            .targets(&[targets::OPPONENT]),
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
    ],
    ..oracle::HIEROPHANTS_CHALICE
};
