use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "... this enchantment deals X damage to that player, where X is the number of untapped lands they control." (CR 608.2h):
/// counted as the ability resolves (the ruling).
fn damage_for_untapped_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let lands = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Land) && !g.obj(id).tapped).count() as u32;
    effects::damage_that_player(g, item, lands)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_PLAYERS_END_STEP,
        damage_for_untapped_lands,
        "At the beginning of each player's end step, this enchantment deals X damage to that player, where X is the number of untapped lands they control.",
    )],
    ..oracle::CITADEL_OF_PAIN
};
