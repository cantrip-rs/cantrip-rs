use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "This creature gets +2/+2 until end of turn. If a Saproling was sacrificed this way, you gain 2 life." (CR 611.2a, 608.2h): the
/// pump is first; then the creature the cost sacrificed counts if it had the Saproling creature type as it last existed on the
/// battlefield, whether it was a token, a changeling (CR 702.73a) or any other Saproling.
fn pump_and_gain_2_if_a_saproling_was_sacrificed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets::<2, 2>(g, item)?;
    g.end_sentence();
    let saproling = g.words(item.object).subtype(Subtype::Saproling);
    if g.cost_objects(item).iter().any(|&creature| g.chars(creature).has_subtype(saproling)) {
        effects::gain_life(g, item, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}").and(sacrifice(1, targets::filters::another_creature)),
        pump_and_gain_2_if_a_saproling_was_sacrificed,
        "{1}, Sacrifice another creature: This creature gets +2/+2 until end of turn. If a Saproling was sacrificed this way, you gain 2 life.",
    )],
    ..oracle::THALLID_OMNIVORE
};
