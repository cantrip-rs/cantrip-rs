use cantrip_api::*;
use cantrip_mechanics::{each_opponent_sacrifices, poison};
use cantrip_oracle as oracle;

fn creature_or_planeswalker(q: &dyn Query, id: ObjectId) -> bool {
    let chars = q.chars(id);
    chars.is(CardType::Creature) || chars.is(CardType::Planeswalker)
}

/// "Each opponent sacrifices a creature or planeswalker of their choice and gets a poison counter." (CR 701.21a, 101.4, 122.1f):
/// every opponent chooses, the chosen permanents are sacrificed together, then each opponent gets the counter, whether or not they
/// had anything to sacrifice (the ruling, CR 609.3).
fn sacrifice_and_poison(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_sacrifices(g, item.controller, item.object, 1, creature_or_planeswalker)?;
    poison::each_opponent_gets(g, item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], sacrifice_and_poison), ..oracle::VRASKAS_FALL };
