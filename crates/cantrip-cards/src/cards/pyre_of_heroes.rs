use cantrip_api::*;
use cantrip_mechanics::{library, select, statics, targets::filters};
use cantrip_oracle as oracle;

/// "That shares a creature type with the sacrificed creature" (CR 205.3m): `sacrificed` is its object id, and its types are
/// those it last had on the battlefield (CR 608.2h), all of them for a changeling.
fn shares_a_type_with_the_sacrificed_creature(q: &dyn Query, choice: &Choice, sacrificed: u32) -> Verdict {
    let types = q.chars(ObjectId(sacrificed)).subtypes;
    Verdict::each(choice, |card| statics::shares_creature_type(types, q.chars(card).subtypes))
}

/// "Search your library for a creature card that shares a creature type with the sacrificed creature and has mana value equal
/// to 1 plus that creature's mana value. Put that card onto the battlefield, then shuffle." (CR 608.2h, 701.23, 701.24, 202.3):
/// both are read of the creature as it last existed, an X in its cost being 0.
fn search_for_the_next_hero(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&sacrificed) = g.cost_objects(item).first() else { return Ok(()) };
    let rule = select::CREATURE_CARD
        .with(select::mana_value_exactly(g.mana_value(sacrificed) + 1))
        .with(select::part(&(shares_a_type_with_the_sacrificed_creature as SelectFn), sacrificed.0, "that shares a creature type with the sacrificed creature"));
    library::find_to_battlefield(g, item.controller, item.object, rule, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}, {T}").and(sacrifice(1, filters::creature)),
        search_for_the_next_hero,
        "{2}, {T}, Sacrifice a creature: Search your library for a creature card that shares a creature type with the sacrificed creature and has mana value equal to 1 plus that creature's mana value. Put that card onto the battlefield, then shuffle. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    ..oracle::PYRE_OF_HEROES
};
