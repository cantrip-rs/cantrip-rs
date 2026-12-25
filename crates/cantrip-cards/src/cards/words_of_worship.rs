use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "... you gain 5 life instead" (CR 119.3, 614.6): for the player who activated the ability, whose draw was replaced.
fn gain_five_life(_: &mut dyn Game, asker: &Asker, _: ObjectId, _: &[Replaced]) -> Vec<Together> {
    vec![Together::Life { player: asker.controller, amount: 5 }]
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}"),
        replacements::make_replacement_this_turn,
        "{1}: The next time you would draw a card this turn, you gain 5 life instead.",
    )],
    granted_replacements: &[replacements::next_draw_this_turn_instead("you gain 5 life instead")
        .then(gain_five_life)
        .text("The next time you would draw a card this turn, you gain 5 life instead.")],
    ..oracle::WORDS_OF_WORSHIP
};
