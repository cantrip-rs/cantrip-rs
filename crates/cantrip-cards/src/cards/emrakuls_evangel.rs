use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// Where the part that sacrifices the others is among the cost's: after {T} and "Sacrifice this creature".
const OTHERS: usize = 2;

/// "Other non-Eldrazi creatures" (CR 205.3m, 612.2): the source is already taken by the part before.
fn non_eldrazi_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    let c = q.chars(id);
    c.is(CardType::Creature) && !c.has_subtype(q.words(asker.source).subtype(Subtype::Eldrazi))
}

/// "Create a 3/2 colorless Eldrazi Horror creature token for each creature sacrificed this way." (CR 701.21a, 111.4): the others
/// the cost took, and this one as it last existed, if it was a creature (CR 608.2h).
fn a_horror_for_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others = g.history().ability_cost_objects(item.serial, CostPart(OTHERS)).count() as u32;
    let this = u32::from(g.chars(item.object).is(CardType::Creature));
    tokens::create(g, item.controller, &tokens::ELDRAZI_HORROR, others + this)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP.and(SACRIFICE_THIS).and(measured(&pay::chosen::SACRIFICE, non_eldrazi_creature)),
        a_horror_for_each,
        "{T}, Sacrifice this creature and any number of other non-Eldrazi creatures: Create a 3/2 colorless Eldrazi Horror creature token for each creature sacrificed this way.",
    )],
    ..oracle::EMRAKULS_EVANGEL
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_HORROR];
