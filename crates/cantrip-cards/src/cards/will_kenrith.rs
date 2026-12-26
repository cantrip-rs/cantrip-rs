use cantrip_api::*;
use cantrip_mechanics::{copy, partner_with, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "+2: Until your next turn, up to two target creatures each have base power and toughness 0/3 and lose all abilities." (CR 613.1f,
/// 613.4b, 611.2a): counters and other changes still apply on top, and an ability a creature gains later stays (the rulings).
fn plus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    let until = Duration::UntilNextTurnOf(item.controller);
    instruction(g, |g| {
        for creature in creatures {
            g.add_effect(item.object, creature, EffectKind::LoseAllAbilities, until);
            g.add_effect(item.object, creature, EffectKind::SetPt(0, 3), until);
        }
    });
    Ok(())
}

/// The spells of the player the effect was made for (`EffectKind::SpellCostChange`) that are instants, sorceries or planeswalkers.
fn instants_sorceries_and_planeswalkers_less(q: &dyn Query, _: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    let Costed::Spell(spell) = costed else { return CostDelta::NONE };
    let chars = q.chars(spell);
    if [CardType::Instant, CardType::Sorcery, CardType::Planeswalker].into_iter().any(|t| chars.is(t)) { CostDelta::less(2) } else { CostDelta::NONE }
}

/// "−2: Target player draws two cards. Until your next turn, instant, sorcery, and planeswalker spells that player casts cost {2} less
/// to cast." (CR 601.2f, 611.2a): "your" is this ability's controller, whoever the target is, and the effect outlives Will.
fn minus_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.draw(player, 2);
    g.end_sentence();
    let kind = EffectKind::SpellCostChange { card: item.ability.card, index: 0, player, value: 0 };
    g.add_player_effect(item.controller, item.object, kind, Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

/// The emblem (CR 114.2): the copy is not cast, so it does not trigger this again (CR 707.10, the ruling).
pub static EMBLEM: CardDef = CardDef {
    name: "Will Kenrith emblem",
    has_cost: false,
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        copy::copy_the_cast_spell,
        "Whenever you cast an instant or sorcery spell, copy it. You may choose new targets for the copy.",
    )],
    text: "Whenever you cast an instant or sorcery spell, copy it. You may choose new targets for the copy.",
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
        ability(
            loyalty(2),
            plus_two,
            "+2: Until your next turn, up to two target creatures each have base power and toughness 0/3 and lose all abilities.",
        )
        .targets(&[targets::CREATURE.between(0, 2)]),
        ability(
            loyalty(-2),
            minus_two,
            "\u{2212}2: Target player draws two cards. Until your next turn, instant, sorcery, and planeswalker spells that player casts cost {2} less to cast.",
        )
        .targets(&[targets::PLAYER]),
        ability(
            loyalty(-8),
            minus_eight,
            "\u{2212}8: Target player gets an emblem with \"Whenever you cast an instant or sorcery spell, copy it. You may choose new targets for the copy.\"",
        )
        .targets(&[targets::PLAYER]),
        partner_with!("Rowan Kenrith", "Partner with Rowan Kenrith"),
    ],
    lasting_cost_changes: &[LastingCostChange {
        text: "Instant, sorcery, and planeswalker spells you cast cost {2} less to cast until the next turn of the player whose Will Kenrith's ability it was.",
        change: instants_sorceries_and_planeswalkers_less,
        next: None,
    }],
    ..oracle::WILL_KENRITH
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
