use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You may cast target instant or sorcery card ... from your graveyard. If that spell would be put into your graveyard, exile it
/// instead. If you cast a spell this way, put a +1/+1 counter on Helmut Zemo." The cast pays its mana cost (CR 601.2f-h). A cast
/// given up is not a cast (CR 734.1), and the card is then still in the graveyard, so the counter goes on only when the card's
/// object has become the spell (`became`, as `choose::cast_up_to_free` reads a cast).
fn may_cast_target_then_counter_if_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    effects::may_cast_first_target_exiling_it_paying_costs(g, item)?;
    if g.obj(card).became.is_some() {
        effects::plus_one_counter_on_this(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, may_cast_target_then_counter_if_cast, "Whenever Helmut Zemo attacks, you may cast target instant or sorcery card with mana value less than or equal to his power from your graveyard. If that spell would be put into your graveyard, exile it instead. If you cast a spell this way, put a +1/+1 counter on Helmut Zemo.")
        .targets(&[target(targets::instant_or_sorcery_card_in_your_graveyard_up_to_source_power)])],
    ..oracle::HELMUT_ZEMO_MASTERMIND
};
