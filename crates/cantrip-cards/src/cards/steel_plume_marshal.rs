use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Other attacking creatures you control with flying get +2/+2 until end of turn" (CR 611.2c, 702.9): the creatures attacking as
/// the ability resolves, other than this creature, that its controller controls and that have flying then.
fn other_attacking_fliers_get_plus_two_plus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (source, you) = (item.object, item.controller);
    effects::pump_creatures_where(
        g,
        source,
        move |g, id| id != source && g.is_attacking(id) && g.controller(id) == you && g.chars(id).keywords.has(Keyword::Flying),
        2,
        2,
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        other_attacking_fliers_get_plus_two_plus_two,
        "Whenever this creature attacks, other attacking creatures you control with flying get +2/+2 until end of turn.",
    )],
    ..oracle::STEEL_PLUME_MARSHAL
};
