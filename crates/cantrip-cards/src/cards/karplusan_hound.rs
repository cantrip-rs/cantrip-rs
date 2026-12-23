use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "If you control a Chandra planeswalker" (CR 205.3j): a planeswalker with the subtype Chandra that its controller controls. The
/// condition is read again as the trigger resolves (CR 603.4).
fn you_control_a_chandra(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| {
        let chars = q.chars(id);
        chars.is(CardType::Planeswalker) && chars.has_subtype(Subtype::Chandra)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::damage_first_target::<2>,
        "Whenever this creature attacks, if you control a Chandra planeswalker, this creature deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])
    .condition(you_control_a_chandra)],
    ..oracle::KARPLUSAN_HOUND
};
