use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Attacking creatures with flying get +2/+0 until end of turn" (CR 611.2c, 702.9): the attacking creatures with flying as the
/// ability resolves, whoever controls them.
fn attacking_fliers_get_plus_two_zero(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_creatures_where(g, item.object, |g, id| g.is_attacking(id) && g.chars(id).keywords.has(Keyword::Flying), 2, 0);
    Ok(())
}

/// "Blocking creatures with flying get +0/+2 until end of turn" (CR 611.2c, 702.9): the blocking creatures with flying as the
/// ability resolves, whoever controls them.
fn blocking_fliers_get_zero_plus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_creatures_where(g, item.object, |g, id| g.is_blocking(id) && g.chars(id).keywords.has(Keyword::Flying), 0, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            attacking_fliers_get_plus_two_zero,
            "Whenever Kangee attacks, attacking creatures with flying get +2/+0 until end of turn.",
        ),
        triggered(
            triggers::THIS_BLOCKS,
            blocking_fliers_get_zero_plus_two,
            "Whenever Kangee blocks, blocking creatures with flying get +0/+2 until end of turn.",
        ),
    ],
    ..oracle::KANGEE_SKY_WARDEN
};
