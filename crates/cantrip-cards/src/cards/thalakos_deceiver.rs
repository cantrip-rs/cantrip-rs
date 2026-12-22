use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

static SACRIFICE: Question = Question::new(
    "SacrificeThalakosDeceiver", "sacrifice this creature?",
    "If you do, gain control of the chosen creature indefinitely", "Sacrifice", "Don't sacrifice",
);

/// The target is checked as the ability resolves (CR 608.2b): with it illegal, nothing happens and there is no sacrifice.
/// Sacrificing is an effect here, not a cost (CR 608.2c, 701.21a). The control change has no end (CR 611.2c, 613.1b).
fn sacrifice_and_steal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(victim) = targets::object(g, item, 0) else { return Ok(()) };
    if g.can_sacrifice(item.controller, item.object)
        && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&SACRIFICE))?
        && !g.sacrifice(item.controller, &[item.object]).is_empty()
    {
        g.add_effect(item.object, victim, EffectKind::Control(item.controller), Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::UNBLOCKED, triggers::this_attacks_and_isnt_blocked),
            sacrifice_and_steal,
            "Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do, gain control of target creature. (This effect lasts indefinitely.)",
        ).targets(&[targets::CREATURE]),
    ],
    ..oracle::THALAKOS_DECEIVER
};
