use cantrip_api::*;
use cantrip_mechanics::{choose, statics};
use cantrip_oracle as oracle;

/// "Xantcha ... can't attack its owner or planeswalkers its owner controls" (CR 508.1c, 108.3): it says nothing of battles, so Xantcha may
/// attack one its owner controls or protects (CR 310.9b), and must if it can attack nothing else (CR 508.1d).
fn not_its_owner_or_their_planeswalkers(q: &dyn Query, me: &Asker, attacker: ObjectId, defender: Target) -> bool {
    let owner = q.obj(me.source).owner;
    attacker != me.source
        || match defender {
            Target::Player(p) => p != owner,
            Target::Object(id) => !q.chars(id).is(CardType::Planeswalker) || q.controller(id) != owner,
            _ => true,
        }
}

/// "Xantcha's controller loses 2 life and you draw a card" (CR 119.3, 121.1): its controller as this resolves, or the last one it
/// had (CR 608.2h), and the player who activated the ability (CR 113.8), who may be the same.
fn its_controller_loses_two_and_you_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(g.controller(item.object), 2);
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters_under: Some(choose::enters_under_an_opponent),
    statics: &[static_ability(
        Layer::Ability,
        statics::itself,
        statics::attacks_each_combat_if_able,
        "Xantcha attacks each combat if able and can't attack its owner or planeswalkers its owner controls.",
    )],
    attack_rules: &[not_its_owner_or_their_planeswalkers],
    abilities: &[ability(
        cost("{3}"),
        its_controller_loses_two_and_you_draw,
        "{3}: Xantcha's controller loses 2 life and you draw a card. Any player may activate this ability.",
    )
    .any_player_may_activate()],
    ..oracle::XANTCHA_SLEEPER_AGENT
};
