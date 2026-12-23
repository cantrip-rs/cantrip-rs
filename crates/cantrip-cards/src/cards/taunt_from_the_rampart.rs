use cantrip_api::*;
use cantrip_mechanics::goad;
use cantrip_oracle as oracle;

/// "Goad all creatures your opponents control. Until your next turn, those creatures can't block." (CR 701.15a, 509.1b): the creatures
/// are the ones on the battlefield as the spell resolves; one that comes later is neither goaded nor kept from blocking (CR 611.2c).
fn goad_all_then_cant_block(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Creature) && g.controller(id) != item.controller).collect();
    goad::goad_each(g, item, &creatures);
    g.end_sentence();
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::CantBlock, Duration::UntilNextTurnOf(item.controller));
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], goad_all_then_cant_block),
    ..oracle::TAUNT_FROM_THE_RAMPART
};
