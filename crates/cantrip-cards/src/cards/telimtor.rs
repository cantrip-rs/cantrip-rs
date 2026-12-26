use cantrip_api::*;
use cantrip_mechanics::{effects, flanking, triggers};
use cantrip_oracle as oracle;

// "Whenever Telim'Tor attacks, all attacking creatures with flanking get +1/+1 until end of turn." (CR 611.2c, 702.25a)
fn attacking_creatures_with_flanking_get_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let source = item.object;
    effects::pump_creatures_where(
        g,
        source,
        |g: &dyn Game, id| g.is_attacking(id) && flanking::has_flanking(g, id),
        1,
        1,
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        flanking::TRIGGER,
        triggered(
            triggers::THIS_ATTACKS,
            attacking_creatures_with_flanking_get_plus_one,
            "Whenever Telim'Tor attacks, all attacking creatures with flanking get +1/+1 until end of turn.",
        ),
    ],
    ..oracle::TELIMTOR
};
