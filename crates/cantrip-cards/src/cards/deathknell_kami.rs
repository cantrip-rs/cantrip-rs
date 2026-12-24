use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, soulshift};
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 until end of turn. Sacrifice it at the beginning of the next end step." (CR 611.2a, 603.7): the
/// sacrifice is a delayed trigger about this object, whether or not it is still there to pump (CR 400.7), and sacrifices only
/// that same object (CR 603.7c). Each activation makes one.
fn pump_then_sacrifice_at_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets::<1, 1>(g, item)?;
    delayed::at_next_end_step(g, item, 0, Target::Object(item.object));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}"),
            pump_then_sacrifice_at_end_step,
            "{2}: This creature gets +1/+1 until end of turn. Sacrifice it at the beginning of the next end step.",
        ),
        soulshift::trigger::<1>("Soulshift 1"),
    ],
    delayed: &[delayed_trigger(delayed::sacrifice_subject, "Sacrifice it at the beginning of the next end step.")],
    ..oracle::DEATHKNELL_KAMI
};
