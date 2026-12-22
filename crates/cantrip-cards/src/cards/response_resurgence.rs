use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Creatures you control gain first strike and vigilance until end of turn" (CR 611.2): the keywords go to the creatures you
/// control as Resurgence resolves, and no creature that enters later gains them. "After this main phase, there is an additional
/// combat phase followed by an additional main phase" (CR 500.8): both are inserted directly after the main phase under
/// way, in the order printed.
fn creatures_gain_first_strike_and_vigilance_then_add_phases(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_gain(g, item, &[Keyword::FirstStrike, Keyword::Vigilance]);
    g.end_sentence();
    g.add_phases(PhaseAnchor::Current, &[PhaseSpec::Whole(Phase::Combat), PhaseSpec::Whole(Phase::Main)]);
    Ok(())
}

/// Response: "Response deals 5 damage to target attacking or blocking creature."
pub static RESPONSE: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_OR_BLOCKING_CREATURE], effects::damage_first_target::<5>),
    ..oracle::RESPONSE
};

/// Resurgence: "Creatures you control gain first strike and vigilance until end of turn. After this main phase, there is an
/// additional combat phase followed by an additional main phase." A sorcery, so it is cast only in a main phase of
/// its controller's turn with an empty stack (CR 307.1).
pub static RESURGENCE: CardDef = CardDef {
    spell: spell(&[], creatures_gain_first_strike_and_vigilance_then_add_phases),
    ..oracle::RESURGENCE
};

pub static CARD: CardDef = CardDef { split: Some((&RESPONSE, &RESURGENCE)), ..oracle::RESPONSE_RESURGENCE };

pub static EXTRA: &[&CardDef] = &[&RESPONSE, &RESURGENCE];
