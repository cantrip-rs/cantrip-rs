use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_mechanics::{effects, select, unearth};
use cantrip_oracle as oracle;

/// "That player loses life equal to the number of creatures they control unless they sacrifice a creature of their choice"
/// (CR 118.12, 608.2d, 608.2h): the number is counted as the ability resolves; the player may sacrifice a creature instead, and only
/// when they do not is the life lost.
fn player_loses_life_unless_sacrifices(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let creatures = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).count() as i32;
    let rule = Selection::of(select::up_to(1), &[select::CREATURE]).called("creature");
    if effects::may_sacrifice(g, player, item.object, rule)?.is_empty() {
        g.lose_life(player, creatures);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            player_loses_life_unless_sacrifices,
            "Whenever this creature deals combat damage to a player, that player loses life equal to the number of creatures they control unless they sacrifice a creature of their choice.",
        ),
        unearth::ability(mana("{6}{B}{B}"), "Unearth {6}{B}{B}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::TOMB_BLADE
};
