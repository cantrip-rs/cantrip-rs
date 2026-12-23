use cantrip_api::*;
use cantrip_mechanics::{effects, prevention, targets, triggers};
use cantrip_oracle as oracle;

/// "Prevent the next 3 damage that would be dealt to any target this turn." (CR 615.7)
fn prevent_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::next_damage_to_target(g, item, 0, 0, 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{W}, Sacrifice this creature: Prevent the next 3 damage that would be dealt to any target this turn."
        ability(cost("{W}").and(SACRIFICE_THIS), prevent_three, "{W}, Sacrifice this creature: Prevent the next 3 damage that would be dealt to any target this turn.")
            .targets(&[targets::ANY]),
        // "Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand." (CR 113.6k)
        triggered(
            triggers::MULTICOLORED_SPELL_YOU_CAST,
            effects::may_return_this_card_to_hand,
            "Whenever you cast a multicolored spell, you may return this card from your graveyard to your hand.",
        )
        .functions_in(IN_A_GRAVEYARD),
    ],
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next 3 damage that would be dealt to any target this turn.")],
    ..oracle::AURORA_EIDOLON
};
