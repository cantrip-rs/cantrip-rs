use cantrip_api::*;
use cantrip_mechanics::{each_discards_cards, each_opponent_sacrifices, vote};
use cantrip_oracle as oracle;

/// "Each opponent sacrifices a creature of their choice for each death vote and discards a card for each taxes vote": the
/// opponents' creatures all together, then their cards all together (the ruling); an opponent with fewer gives up all.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let [death, taxes] = vote::for_options::<2>(g, item, &CARD)?;
    each_opponent_sacrifices(g, item.controller, item.object, count_u32(death.len()), |q, id| q.chars(id).is(CardType::Creature))?;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&player| player != item.controller).collect();
    each_discards_cards(g, &opponents, item.object, count_u32(taxes.len()))?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), labels: &["death", "taxes"], ..oracle::CAPITAL_PUNISHMENT };
