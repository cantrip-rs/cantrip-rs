use cantrip_api::*;
use cantrip_mechanics::{hand, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// Imprint (CR 607.2a): "you may exile a nonland card from your hand", exiled with this artifact.
fn imprint(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::exile_from_your_hand_with(g, item, select::NONLAND_CARD)?;
    Ok(())
}

/// "Spells you cast that share a card type with the exiled card cost {2} less to cast" (CR 601.2f, 205.2a, 607.2a): {2} however many
/// card types they share (the 2011-01-01 ruling).
fn two_less_if_they_share_a_card_type(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    let shares = |card: ObjectId| select::objects_share_a_card_type(q, &[spell, card]);
    if player == q.controller(source) && q.exiled_with(q.text_linked(source)).into_iter().any(shares) {
        return CostDelta::less(2);
    }
    CostDelta::NONE
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, imprint, "Imprint \u{2014} When this artifact enters, you may exile a nonland card from your hand.")],
    cost_changes: &[two_less_if_they_share_a_card_type],
    ..oracle::SEMBLANCE_ANVIL
};
