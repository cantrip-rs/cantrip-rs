use cantrip_api::*;
use cantrip_mechanics::{effects, encore, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, attacking creatures with flying get +1/+1 until end of turn" (CR 508.1, 611.2c): the creatures
/// attacking as it resolves that have flying, this one among them when it flies.
fn attacking_fliers_get_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_creatures_where(g, item.object, |q, id| q.is_attacking(id) && q.chars(id).keywords.has(Keyword::Flying), 1, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            attacking_fliers_get_plus_one,
            "Whenever this creature attacks, attacking creatures with flying get +1/+1 until end of turn.",
        ),
        encore::ability(
            mana("{5}{W}"),
            "Encore {5}{W} ({5}{W}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)",
        ),
    ],
    delayed: &[encore::SACRIFICE],
    ..oracle::KANGEES_LIEUTENANT
};
