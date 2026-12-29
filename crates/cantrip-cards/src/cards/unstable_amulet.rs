use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

/// "Exile the top card of your library. You may play it until you exile another card with this artifact." (CR 701.13a, 611.2a)
fn exile_top_playable_until_another(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::exile_top_play_until_another_exiled_with(g, item.controller, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<2>, "When this artifact enters, you get {E}{E} (two energy counters)."),
        triggered(
            triggers::YOU_CAST_A_SPELL_FROM_OUTSIDE_YOUR_HAND,
            effects::damage_each_opponent_n::<1>,
            "Whenever you cast a spell from anywhere other than your hand, this artifact deals 1 damage to each opponent.",
        ),
        ability(
            TAP.and(Cost::pay_energy(2)),
            exile_top_playable_until_another,
            "{T}, Pay {E}{E}: Exile the top card of your library. You may play it until you exile another card with this artifact.",
        ),
    ],
    ..oracle::UNSTABLE_AMULET
};
