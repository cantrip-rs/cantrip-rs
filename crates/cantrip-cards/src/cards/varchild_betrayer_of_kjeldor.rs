use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

fn that_player_creates_that_many_survivors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        tokens::create(g, player, &tokens::SURVIVOR, item.matched_damage_amount())?;
    }
    Ok(())
}

fn is_survivor(q: &dyn Query, source: ObjectId, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(source).subtype(Subtype::Survivor))
}

/// "Survivors your opponents control can't block", whoever attacks (CR 509.1b).
fn opponents_survivors_cant_block(q: &dyn Query, source: ObjectId, blocker: ObjectId, _: ObjectId) -> bool {
    !(is_survivor(q, source, blocker) && q.controller(blocker) != q.controller(source))
}

fn opponents_survivors_cant_attack_you(q: &dyn Query, asker: &Asker, attacker: ObjectId, at: Target) -> bool {
    !(is_survivor(q, asker.source, attacker)
        && q.controller(attacker) != asker.controller
        && statics::attacks_you_or_your_planeswalker(q, asker, at))
}

fn gain_control_of_all_survivors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let survivors: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| is_survivor(g, item.object, id)).collect();
    g.gain_control_of_all(item.object, &survivors, item.controller, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    block_rules: &[opponents_survivors_cant_block],
    attack_rules: &[opponents_survivors_cant_attack_you],
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
            that_player_creates_that_many_survivors,
            "Whenever Varchild deals combat damage to a player, that player creates that many 1/1 red Survivor creature tokens.",
        )
        .damage_amount(),
        triggered(triggers::THIS_LEAVES, gain_control_of_all_survivors, "When Varchild leaves the battlefield, gain control of all Survivors."),
    ],
    ..oracle::VARCHILD_BETRAYER_OF_KJELDOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::SURVIVOR];
