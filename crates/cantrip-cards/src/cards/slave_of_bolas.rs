use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature. Untap that creature. It gains haste until end of turn. Sacrifice it at the beginning of the next end
/// step." (CR 611.2a, 613.1b, 702.10, 603.7): the control has no duration.
fn enslave(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = effects::gain_control_untap_haste_for(g, item, Duration::Indefinite) {
        g.end_sentence();
        delayed::at_next_end_step(g, item, 0, Target::Object(creature));
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], enslave),
    delayed: &[delayed_trigger(delayed::sacrifice_subject, "Sacrifice it at the beginning of the next end step.")],
    ..oracle::SLAVE_OF_BOLAS
};
