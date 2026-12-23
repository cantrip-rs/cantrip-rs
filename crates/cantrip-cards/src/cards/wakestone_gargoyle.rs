use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creatures you control with defender can attack this turn as though they didn't have defender" (CR 702.3b, 609.4), put on every
/// permanent its controller has as it resolves: it changes no characteristic, so a creature that gains defender later in the turn has
/// it too (CR 611.2c). It should also reach one that enters later; the engine has no lasting rule for that yet.
fn your_defenders_attack_despite_defender(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = g.permanents_of(item.controller);
    instruction(g, |g| {
        for id in permanents {
            g.add_effect(item.object, id, EffectKind::CanAttackDespiteDefender, Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{W}"),
        your_defenders_attack_despite_defender,
        "{1}{W}: Creatures you control with defender can attack this turn as though they didn't have defender.",
    )],
    ..oracle::WAKESTONE_GARGOYLE
};
