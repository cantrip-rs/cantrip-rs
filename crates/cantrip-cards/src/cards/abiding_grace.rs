use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target creature card with mana value 1 from your graveyard" (CR 115.1, 202.3): exactly 1, {X} being 0 there (CR 202.3e, the
/// ruling).
fn creature_card_with_mana_value_1_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature]) && matches!(t, Target::Object(id) if q.mana_value(id) == 1)
}

static MODAL: ModalDef = modes(&[
    mode(|g, item| effects::gain_life(g, item, 1), "You gain 1 life."),
    mode(effects::return_first_target_to_battlefield, "Return target creature card with mana value 1 from your graveyard to the battlefield.")
        .targets(&[target(creature_card_with_mana_value_1_in_your_graveyard)]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::YOUR_END_STEP,
        &MODAL,
        "At the beginning of your end step, choose one \u{2014} You gain 1 life; or return target creature card with mana value 1 from your graveyard to the battlefield.",
    )],
    ..oracle::ABIDING_GRACE
};
