use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Each attacking Human gains flying until end of turn." (CR 611.2c): the Humans attacking as this resolves, any player's, and none
/// that attacks or becomes a Human later.
fn each_attacking_human_gains_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let human = g.words(item.object).subtype(Subtype::Human);
    effects::attacking_creatures_where_gain(g, item.object, Keywords::of(&[Keyword::Flying]), |g, id| g.chars(id).has_subtype(human));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        each_attacking_human_gains_flying,
        "Whenever this creature attacks, each attacking Human gains flying until end of turn.",
    )],
    ..oracle::CAVALRY_PEGASUS
};
