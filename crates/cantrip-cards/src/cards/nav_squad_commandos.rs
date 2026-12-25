use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 until end of turn. Untap it." Two sentences: the pump, then the untap.
fn pump_then_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets::<1, 1>(g, item)?;
    g.end_sentence();
    effects::untap_self(g, item)
}

/// "Whenever this creature and at least two other creatures attack, this creature gets +1/+1 until end of turn. Untap it."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        pump_then_untap,
        "Whenever this creature and at least two other creatures attack, this creature gets +1/+1 until end of turn. Untap it.",
    )],
    ..oracle::NAV_SQUAD_COMMANDOS
};
