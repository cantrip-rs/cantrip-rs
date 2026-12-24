use cantrip_api::*;
use cantrip_mechanics::{effects, encore, triggers};
use cantrip_oracle as oracle;

/// "When this creature dies, non-Elf creatures get -3/-3 until end of turn" (CR 603.10a, 611.2a): the Elf subtype is read from the
/// dying creature, and every creature on the battlefield then that lacks it gets -3/-3 in one effect.
fn non_elves_get_minus_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let elf = g.words(item.object).subtype(Subtype::Elf);
    effects::pump_creatures_where(g, item.object, |q, id| !q.chars(id).has_subtype(elf), -3, -3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_DIES, non_elves_get_minus_three, "When this creature dies, non-Elf creatures get -3/-3 until end of turn."),
        encore::ability(
            mana("{5}{B}{B}"),
            "Encore {5}{B}{B} ({5}{B}{B}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::ELVISH_DREADLORD
};
