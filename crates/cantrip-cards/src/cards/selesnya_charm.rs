use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Target creature with power 5 or greater" (CR 115.1), judged again as it resolves (CR 608.2b).
fn creature_with_power_five_or_greater(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).power.is_some_and(|power| power >= 5))
}

/// "Choose one" (CR 700.2).
static MODAL: ModalDef = modes(&[
    mode(effects::target_creature_gets_and_gains_trample::<2, 2>, "Target creature gets +2/+2 and gains trample until end of turn.")
        .targets(&[targets::CREATURE]),
    mode(effects::exile_first_target, "Exile target creature with power 5 or greater.")
        .targets(&[target(creature_with_power_five_or_greater)]),
    mode(tokens::create_a_knight, "Create a 2/2 white Knight creature token with vigilance."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::SELESNYA_CHARM };

pub static EXTRA: &[&CardDef] = &[&tokens::KNIGHT];
