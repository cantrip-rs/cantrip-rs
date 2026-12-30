use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, replacements, triggers};
use cantrip_oracle as oracle;

/// "All damage Wolverine would deal" (CR 614.1a): combat or not, to anything.
fn damage_wolverine_would_deal(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.source == asker.source)
}

/// "If Wolverine dealt damage to another creature this turn" (CR 603.4): one that was a creature as it was dealt the damage (CR
/// 120.3d-e), whatever it is by now and whether or not it is still there.
fn dealt_damage_to_another_creature(q: &dyn Query, asker: &Asker) -> bool {
    q.history().this_turn().iter().any(|r| {
        matches!(r.event, Event::Damage { source, target: Target::Object(hurt), amount, kind, .. }
            if source == asker.source && hurt != asker.source && amount > 0 && kind.dealt_to_creature())
    })
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(ReplacementKind::Damage, damage_wolverine_would_deal, replacements::double_that_damage, "double all damage Wolverine would deal")],
    abilities: &[
        triggered(
            triggers::EACH_END_STEP,
            effects::plus_one_counter_on_this,
            "At the beginning of each end step, if Wolverine dealt damage to another creature this turn, put a +1/+1 counter on him.",
        )
        .condition(dealt_damage_to_another_creature),
        ability(
            cost("{1}{G}"),
            regenerate::this_effect,
            "{1}{G}: Regenerate Wolverine. (The next time he would be destroyed this turn, instead tap him, remove him from combat, and heal all damage on him.)",
        ),
    ],
    ..oracle::WOLVERINE_BEST_THERE_IS
};
