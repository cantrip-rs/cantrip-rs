use cantrip_api::*;
use cantrip_mechanics::triggers::EACH_UPKEEP;
use cantrip_oracle as oracle;

/// "Untap all creatures and lands." (CR 701.26b): every permanent that is either, whoever controls it, untapped together.
fn untap_all_creatures_and_lands(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let all: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Creature) || g.chars(id).is(CardType::Land)).collect();
    g.untap_together(&all);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(EACH_UPKEEP, untap_all_creatures_and_lands, "At the beginning of each upkeep, untap all creatures and lands.")],
    ..oracle::AWAKENING
};
