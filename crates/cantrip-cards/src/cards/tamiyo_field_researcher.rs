use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_DEALS_COMBAT_DAMAGE;
use cantrip_mechanics::{delayed, effects, targets, tokens};
use cantrip_oracle as oracle;

/// "+1: Choose up to two target creatures. Until your next turn, whenever either of those creatures deals combat damage, you
/// draw a card." (CR 603.7b-e): one delayed ability for each creature still a legal target as this resolves (the
/// card's delayed ability 0), so two of them dealing combat damage at once are two triggers (the ruling). It is Tamiyo's
/// ability, controlled by the activating player, and goes on after she has left the battlefield.
fn watch_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for creature in targets::legal_objects(g, item) {
        delayed::until_your_next_turn_watching(g, item, 0, creature);
    }
    Ok(())
}

/// "−2: Tap up to two target nonland permanents. They don't untap during their controller's next untap step." (CR 701.26a,
/// 502.3, 611.2a): the permanents still legal are tapped together (CR 608.2c, in the order written), and each is then held
/// tapped through its controller's next untap step, one already tapped as much as one this taps.
fn tap_and_keep_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = targets::legal_objects(g, item);
    g.tap_together(&permanents);
    instruction(g, |g| {
        for &permanent in &permanents {
            g.add_effect(item.object, permanent, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
        }
    });
    Ok(())
}

/// "You may cast spells from your hand without paying their mana costs": an alternative cost a static ability gives (CR 118.9,
/// 601.2b) to the spells its controller casts from their hand, judged on the face being cast; X is 0 (CR 107.3b); additional
/// costs are still paid (CR 118.9d).
fn from_your_hand(q: &dyn Query, asker: &Asker, spell: ObjectId, player: PlayerId) -> bool {
    player == asker.controller && q.obj(spell).zone == Zone::hand(player)
}

pub static EMBLEM: CardDef = CardDef {
    name: "Tamiyo, Field Researcher emblem",
    has_cost: false,
    spell_alternatives: &[SpellAlternative { text: "Without paying its mana cost", applies: from_your_hand, cost: InsteadOfManaCost::WithoutPaying, flash: false, kind: WayKind::Other }],
    text: "You may cast spells from your hand without paying their mana costs.",
    ..CardDef::BLANK
};

/// "−7: Draw three cards. You get an emblem with ..." (CR 114.2): the draw, then the emblem.
fn draw_three_and_emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 3);
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            watch_them,
            "+1: Choose up to two target creatures. Until your next turn, whenever either of those creatures deals combat damage, you draw a card.",
        )
        .targets(&[targets::CREATURE.between(0, 2)]),
        ability(
            loyalty(-2),
            tap_and_keep_tapped,
            "\u{2212}2: Tap up to two target nonland permanents. They don't untap during their controller's next untap step.",
        )
        .targets(&[up_to(2, targets::NONLAND_PERMANENT.filter)]),
        ability(
            loyalty(-7),
            draw_three_and_emblem,
            "\u{2212}7: Draw three cards. You get an emblem with \"You may cast spells from your hand without paying their mana costs.\"",
        ),
    ],
    delayed: &[triggered(
        THIS_DEALS_COMBAT_DAMAGE,
        |g, item| effects::draw(g, item, 1),
        "Whenever either of those creatures deals combat damage, you draw a card.",
    )
    .once_per_batch()],
    ..oracle::TAMIYO_FIELD_RESEARCHER
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM];
