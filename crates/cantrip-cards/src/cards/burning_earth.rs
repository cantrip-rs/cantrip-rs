use cantrip_api::*;
use cantrip_mechanics::{effects, mana};
use cantrip_oracle as oracle;

/// "Whenever a player taps a nonbasic land for mana" (CR 106.12a, 205.4): about the player who tapped it; the land is one
/// without the basic supertype.
fn when_a_player_taps_a_nonbasic_land_for_mana(q: &dyn Query, _: &Asker, event: &Event) -> Option<Fired> {
    let (land, player, _) = mana::land_tapped_for_mana(q, event)?;
    if q.chars(land).supertypes.basic { None } else { Fired::about(Target::Player(player)) }
}

/// "This enchantment deals 1 damage to that player." Not a mana ability (it adds no mana), so it waits and goes on the stack.
fn deal_1_to_that_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_that_player(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::TAPPED_FOR_MANA, when_a_player_taps_a_nonbasic_land_for_mana),
        deal_1_to_that_player,
        "Whenever a player taps a nonbasic land for mana, this enchantment deals 1 damage to that player.",
    )],
    ..oracle::BURNING_EARTH
};
