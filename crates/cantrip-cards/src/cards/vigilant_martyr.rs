use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets};
use cantrip_oracle as oracle;

/// "A spell that targets an enchantment" (CR 115.1): a permanent on the battlefield, whoever controls it.
fn spell_that_targets_an_enchantment(q: &dyn Query, _: &Asker, t: Target) -> bool {
    targets::spell_with_a_target(q, t, |target| {
        matches!(target, Target::Object(id) if targets::permanent(q, id) && q.chars(id).is(CardType::Enchantment))
    })
}

/// "Sacrifice this creature: Regenerate target creature." (CR 701.19a, 701.21a): the sacrifice is paid without tapping, so the
/// Martyr can use it at once even while summoning sick.
/// "{W}{W}, {T}, Sacrifice this creature: Counter target spell that targets an enchantment." (CR 602.2, 701.21a, 701.6): the tap means
/// the Martyr must not be summoning sick (CR 302.6); the sacrifice removes the Martyr, which is paid as part of the cost.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(SACRIFICE_THIS, regenerate::target_effect, "Sacrifice this creature: Regenerate target creature.")
            .targets(&[targets::CREATURE]),
        ability(
            cost("{W}{W}").and(TAP).and(SACRIFICE_THIS),
            effects::counter_first_target,
            "{W}{W}, {T}, Sacrifice this creature: Counter target spell that targets an enchantment.",
        )
        .targets(&[target(spell_that_targets_an_enchantment)]),
    ],
    ..oracle::VIGILANT_MARTYR
};
