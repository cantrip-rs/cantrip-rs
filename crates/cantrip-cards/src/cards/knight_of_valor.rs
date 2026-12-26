use cantrip_api::*;
use cantrip_mechanics::{effects, flanking};
use cantrip_oracle as oracle;

/// "{1}{W}: Each creature without flanking blocking this creature gets -1/-1 until end of turn." The blockers are those
/// blocking the source as it resolves (CR 608.2b, 509.1g); a blocker that is still blocking gets the -1/-1.
fn blockers_without_flanking_get_minus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let blocked = item.object;
    effects::pump_creatures_where(g, item.object, move |g: &dyn Game, id| g.creatures_blocking(blocked).contains(&id) && !flanking::has_flanking(g, id), -1, -1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        flanking::TRIGGER,
        ability(
            cost("{1}{W}"),
            blockers_without_flanking_get_minus_one,
            "{1}{W}: Each creature without flanking blocking this creature gets -1/-1 until end of turn. Activate only once each turn.",
        )
        .once_each_turn(),
    ],
    ..oracle::KNIGHT_OF_VALOR
};
