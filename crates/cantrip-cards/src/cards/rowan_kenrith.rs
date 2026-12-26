use cantrip_api::*;
use cantrip_mechanics::{copy, partner_with, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Each creature that player controls" (CR 611.2c): asked as the rule is read, so a creature that arrives later is one too.
fn creatures_that_player_controls(q: &dyn Query, _: &Asker, about: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && about.player() == Some(q.controller(id))
}

/// "+2: During target player's next turn, each creature that player controls attacks if able." (CR 508.1d, 611.2a): a requirement that
/// waits for that turn and lasts as long as it does.
fn plus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        g.add_lasting_rule(item, 0, Target::Player(player), Duration::DuringNextTurnOf(player));
    }
    Ok(())
}

/// "−2: Rowan Kenrith deals 3 damage to each tapped creature target player controls." (CR 120.2): only the player is a target (the
/// ruling), and the creatures are dealt it together.
fn minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let hits: Vec<(ObjectId, Target, u32)> = g
        .permanents_of(player)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.obj(id).tapped)
        .map(|id| (item.object, Target::Object(id), 3))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

/// The emblem (CR 114.2): any activated ability of its controller's that is no mana ability, a loyalty ability too (the ruling).
pub static EMBLEM: CardDef = CardDef {
    name: "Rowan Kenrith emblem",
    has_cost: false,
    abilities: &[triggered(
        triggers::YOU_ACTIVATE_A_NONMANA_ABILITY,
        copy::copy_the_activated_ability,
        "Whenever you activate an ability that isn't a mana ability, copy it. You may choose new targets for the copy.",
    )],
    text: "Whenever you activate an ability that isn't a mana ability, copy it. You may choose new targets for the copy.",
    ..CardDef::BLANK
};

fn minus_eight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        tokens::create_emblem(g, player, &EMBLEM);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), plus_two, "+2: During target player's next turn, each creature that player controls attacks if able.").targets(&[targets::PLAYER]),
        ability(loyalty(-2), minus_two, "\u{2212}2: Rowan Kenrith deals 3 damage to each tapped creature target player controls.").targets(&[targets::PLAYER]),
        ability(
            loyalty(-8),
            minus_eight,
            "\u{2212}8: Target player gets an emblem with \"Whenever you activate an ability that isn't a mana ability, copy it. You may choose new targets for the copy.\"",
        )
        .targets(&[targets::PLAYER]),
        partner_with!("Will Kenrith", "Partner with Will Kenrith"),
    ],
    lasting_rules: &[LastingRule {
        text: "During target player's next turn, each creature that player controls attacks if able.",
        rule: LastingRuleKind::MustAttack,
        applies: creatures_that_player_controls,
    }],
    ..oracle::ROWAN_KENRITH
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
