use cantrip_api::*;
use cantrip_mechanics::{combat, effects};
use cantrip_oracle as oracle;

/// "Attacking creatures banded with this creature gain trample until end of turn" (CR 702.22c, 611.2c): the other attacking
/// creatures of its band as this resolves.
fn banded_attackers_gain_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    combat::creatures_banded_with_gain(g, item, item.object, Keyword::Trample, |g, id| g.is_attacking(id));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{3}"),
            |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::Banding),
            "{3}: This creature gains banding until end of turn. (Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding you control are blocking or being blocked by a creature, you divide that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)",
        ),
        ability(cost("{3}"), banded_attackers_gain_trample, "{3}: Attacking creatures banded with this creature gain trample until end of turn."),
    ],
    ..oracle::URZAS_ENGINE
};
