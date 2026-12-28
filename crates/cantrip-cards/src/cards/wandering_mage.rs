use cantrip_api::pay::{chosen, PayParts, PayRule};
use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on a creature you control" (CR 118.3): `chosen::BLIGHT`'s payment under its own words. It is not blighting,
/// which is a keyword action this card's text does not use (CR 701.68a), so nothing that asks how much a cost blights counts it.
static PUT_A_COUNTER: PayRule = PayRule { words: |_, _| "Put a -1/-1 counter on a creature you control".into(), ..chosen::BLIGHT };

const PUT_ONE: Cost = Cost { parts: PayParts::one_of(&PUT_A_COUNTER, 1, CounterKind::MinusOne), ..Cost::NONE };

/// "Target Cleric or Wizard creature" (CR 115.1): by either creature type as this card's words name it now (CR 612.2).
fn cleric_or_wizard_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let words = q.words(asker.source);
    (targets::CREATURE.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if [Subtype::Cleric, Subtype::Wizard].iter().any(|&kind| q.chars(id).has_subtype(words.subtype(kind))))
}

fn shield<const INDEX: u8, const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, INDEX, N);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}").and(life(1)), shield::<0, 2>, "{W}, Pay 1 life: Prevent the next 2 damage that would be dealt to target creature this turn.")
            .targets(&[targets::CREATURE]),
        ability(cost("{U}"), shield::<1, 1>, "{U}: Prevent the next 1 damage that would be dealt to target Cleric or Wizard creature this turn.")
            .targets(&[target(cleric_or_wizard_creature)]),
        ability(
            cost("{B}").and(PUT_ONE),
            shield::<2, 2>,
            "{B}, Put a -1/-1 counter on a creature you control: Prevent the next 2 damage that would be dealt to target player or planeswalker this turn.",
        )
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    granted_preventions: &[
        prevention::ANY_DAMAGE.text("Prevent the next 2 damage that would be dealt to target creature this turn."),
        prevention::ANY_DAMAGE.text("Prevent the next 1 damage that would be dealt to target Cleric or Wizard creature this turn."),
        prevention::ANY_DAMAGE.text("Prevent the next 2 damage that would be dealt to target player or planeswalker this turn."),
    ],
    ..oracle::WANDERING_MAGE
};
