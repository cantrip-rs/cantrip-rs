use cantrip_api::*;
use cantrip_mechanics::{effects, target_player_sacrifices_a_creature, targets, triggers};
use cantrip_oracle as oracle;

/// "Each mode must target a different player" (CR 700.2b, 601.2c): no more modes than there are opponents it can target, one of
/// whom need not be targeted (the rulings).
fn opponents_it_can_target(q: &dyn Query, asker: &Asker) -> u32 {
    q.state().opponents(asker.controller).filter(|&p| q.can_target(asker, Target::Player(p))).count() as u32
}

static MODAL: ModalDef = modes(&[
    mode(target_player_sacrifices_a_creature, "Target opponent sacrifices a creature of their choice.").targets(&[targets::OPPONENT]),
    mode(effects::target_player_discards::<2>, "Target opponent discards two cards.").targets(&[targets::OPPONENT_OTHER_THAN_THOSE_CHOSEN]),
    mode(effects::target_player_loses_life::<5>, "Target opponent loses 5 life.").targets(&[targets::OPPONENT_OTHER_THAN_THOSE_CHOSEN]),
])
.choose(1, ModalDef::COUNTED);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_DIES,
        &MODAL,
        "When this creature dies, choose one or more. Each mode must target a different player.\n\u{2022} Target opponent sacrifices a creature of their choice.\n\u{2022} Target opponent discards two cards.\n\u{2022} Target opponent loses 5 life.",
    )
    .counted_by(opponents_it_can_target)],
    ..oracle::VINDICTIVE_LICH
};
