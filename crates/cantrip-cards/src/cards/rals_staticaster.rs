use cantrip_api::*;
use cantrip_mechanics::{pump, triggers::THIS_ATTACKS};
use cantrip_oracle as oracle;

/// "If you control a Ral planeswalker" (CR 603.4): a planeswalker you control with the subtype Ral.
fn controls_a_ral_planeswalker(q: &dyn Query, player: PlayerId) -> bool {
    q.permanents_of(player).into_iter().any(|id| {
        let chars = q.chars(id);
        chars.is(CardType::Planeswalker) && chars.has_subtype(Subtype::Ral)
    })
}

/// "Whenever this creature attacks, if you control a Ral planeswalker, this creature gets +1/+0 for each card in your hand until
/// end of turn" (CR 608.2h): the hand is counted as the ability resolves. The intervening "if" is the ability's condition.
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.hand_of(item.controller).len() as i32;
    pump(g, item.object, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        grow,
        "Whenever this creature attacks, if you control a Ral planeswalker, this creature gets +1/+0 for each card in your hand until end of turn.",
    )
    .condition(|q, asker| controls_a_ral_planeswalker(q, asker.controller))],
    ..oracle::RALS_STATICASTER
};
