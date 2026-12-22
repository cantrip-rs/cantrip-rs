use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Activate only as a sorcery" (CR 602.5d): in a main phase of its controller's turn with the stack empty.
fn as_a_sorcery(q: &dyn Query, asker: &Asker) -> bool {
    let s = q.state();
    s.turn.active == asker.controller && s.turn.step().is_main() && s.stack.is_empty()
}

/// A mana ability with a sorcery's timing (CR 605.1a, 602.5d): it needs priority, so it never pays for a spell or an ability
/// while its cost is being paid. The timing is a condition, as `sorcery_speed` is not asked of a mana ability.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        cost("{R}").and(RETURN_THIS),
        add_each(&[Mana::C, Mana::C, Mana::R]),
        "{R}, Return this creature to its owner's hand: Add {C}{C}{R}. Activate only as a sorcery.",
    )
    .only_as_an_instant()
    .condition(as_a_sorcery)],
    ..oracle::GRINNING_IGNUS
};
