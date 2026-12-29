use cantrip_api::*;
use cantrip_mechanics::{effects, kicker as kicked, triggers, triggers::creature_you_control_deals_combat_damage_to_player};
use cantrip_oracle as oracle;

/// "You gain 3 life for each time it was kicked" (CR 702.33d, 119.3): once for each of the two kickers paid.
fn gain_three_for_each_kick(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let times = g.obj(item.object).kicked as i32;
    g.gain_life(item.controller, 3 * times);
    Ok(())
}

const REVEAL: Question = Question::new(
    "RevealTopCard",
    "reveal the top card of your library?",
    "It goes into your hand and you lose life equal to its mana value",
    "Reveal it",
    "Don't",
);

/// "You may reveal the top card of your library and put it into your hand. If you do, you lose life equal to its mana value"
/// (CR 608.2d, 701.20, 119.3).
fn may_reveal_and_lose_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&REVEAL))? {
        effects::reveal_top_card_to_hand_you_lose_life_equal_to_its_mana_value(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{G}")),
    optional_cost: Some(kicked::and_or(cost("{W}"))),
    labels: &["Cast without its {W} kicker", "Kicker {W}: you gain 3 more life"],
    abilities: &[
        triggered(triggers::THIS_ENTERS, gain_three_for_each_kick, "When this enchantment enters, you gain 3 life for each time it was kicked."),
        triggered(
            when_asked(EventMask::DAMAGE, creature_you_control_deals_combat_damage_to_player),
            may_reveal_and_lose_life,
            "Whenever one or more creatures you control deal combat damage to a player, you may reveal the top card of your library and put it into your hand. If you do, you lose life equal to its mana value.",
        )
        .sums_per_subject(),
    ],
    ..oracle::STRONGHOLD_ARENA
};
