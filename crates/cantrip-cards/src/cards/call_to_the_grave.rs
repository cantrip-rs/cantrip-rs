use cantrip_api::*;
use cantrip_mechanics::{effects, lands, sacrifice_one_of, targets, triggers};
use cantrip_oracle as oracle;

/// "That player sacrifices a non-Zombie creature of their choice." (CR 701.21a, 612.2): the player whose upkeep it is
/// chooses among their own creatures that aren't Zombies, the word as this enchantment's text now has it; with none, nothing.
fn that_player_sacrifices_a_non_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let asker = g.item_asker(item, player);
    let mut eligible = g.permanents_of(player);
    eligible.retain(|&id| targets::creature_not_of_subtype::<{ lands::sub(Subtype::Zombie) }>(&*g, &asker, Target::Object(id)));
    sacrifice_one_of(g, player, item.object, 1, eligible).map(drop)
}

/// The intervening "if" (CR 603.4).
fn no_creatures(q: &dyn Query, _: &Asker) -> bool {
    !q.state().battlefield().iter().any(|&id| q.chars(id).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EACH_PLAYERS_UPKEEP,
            that_player_sacrifices_a_non_zombie,
            "At the beginning of each player's upkeep, that player sacrifices a non-Zombie creature of their choice.",
        ),
        triggered(
            triggers::EACH_END_STEP,
            effects::sacrifice_self,
            "At the beginning of the end step, if no creatures are on the battlefield, sacrifice this enchantment.",
        )
        .condition(no_creatures),
    ],
    ..oracle::CALL_TO_THE_GRAVE
};
