use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "{T}: Choose target permanent you control. Creatures you control gain protection from each of that permanent's colors until
/// end of turn." The colors are read as the ability resolves; the creatures are fixed then, together (CR 611.2c, one
/// instruction), so a creature that comes under your control later gains nothing. A colorless permanent gives no protection
/// (CR 105.2c, 702.16a); the Elder itself is one of the creatures.
fn protection_from_colors_of_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else {
        return Ok(());
    };
    let colors = g.chars(permanent).colors;
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::Protection(colors), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, protection_from_colors_of_target, "{T}: Choose target permanent you control. Creatures you control gain protection from each of that permanent's colors until end of turn.")
        .targets(&[targets::PERMANENT_YOU_CONTROL])],
    ..oracle::SAMITE_ELDER
};
