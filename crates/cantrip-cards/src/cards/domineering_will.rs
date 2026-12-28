use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player gains control of up to three target nonattacking creatures until end of turn. Untap those creatures. They block this
/// turn if able." (CR 611.2a, 611.2c, 613.1b, 509.1c): the creatures still legal, which change hands at once (CR 603.2c). If the player
/// is no longer a legal target nobody takes them, and the rest happens all the same (CR 608.2b).
fn dominate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    if let Some(player) = targets::player(g, item, 0) {
        g.gain_control_of_all(item.object, &creatures, player, Duration::EndOfTurn);
    }
    g.end_sentence();
    g.untap_together(&creatures);
    g.end_sentence();
    instruction(g, |g| {
        for &creature in &creatures {
            g.add_effect(item.object, creature, EffectKind::MustBlock, Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(
        &[
            targets::PLAYER.labelled("Player who gains control of the creatures"),
            targets::NONATTACKING_CREATURE.between(0, 3).labelled("Nonattacking creatures that player gains control of"),
        ],
        dominate,
    ),
    ..oracle::DOMINEERING_WILL
};
