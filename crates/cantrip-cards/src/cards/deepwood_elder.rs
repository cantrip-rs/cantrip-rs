use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "X target lands become Forests until end of turn" (CR 608.2b, 611.2a): each legal target gets the Forest land type for the turn,
/// the Forest subtype read from the ability's source as it resolves.
fn lands_become_forests(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = targets::legal_objects(g, item);
    let forest = g.words(item.object).subtype(Subtype::Forest);
    instruction(g, |g| {
        for &land in &lands {
            g.add_effect(item.object, land, EffectKind::SetLandType(forest), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{X}{G}{G}, {T}").and(discard_cards(1)), lands_become_forests, "{X}{G}{G}, {T}, Discard a card: X target lands become Forests until end of turn.")
        .targets(&[targets::LAND.counted()])],
    ..oracle::DEEPWOOD_ELDER
};
