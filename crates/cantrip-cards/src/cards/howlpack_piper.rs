use cantrip_api::*;
use cantrip_mechanics::{hand, look_for_card_type, targets, triggers};
use cantrip_oracle as oracle;

/// "You may put a creature card from your hand onto the battlefield. If it's a Wolf or Werewolf, untap this creature." (CR 608.2c,
/// 608.2d, 701.26b): the card is put only if the player chooses one (`hand::may_put_onto_battlefield`), then this creature untaps
/// if the card put is a Wolf or Werewolf as it is on the battlefield (CR 400.7, 608.2c), and this creature is still there.
fn put_a_creature_then_untap_if_wolf_or_werewolf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = hand::may_put_onto_battlefield(g, item.controller, item.object, |c| c.is(CardType::Creature))? else {
        return Ok(());
    };
    if targets::is_wolf_or_werewolf(g, item.object, card) && g.is_on_battlefield(item.object) {
        g.untap(item.object);
    }
    Ok(())
}

/// "Look at the top six cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest
/// on the bottom of your library in a random order." (CR 701.20a, 701.20b): the look is `look_for_card_type` over six.
fn look_at_the_top_six_for_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_for_card_type(g, item.controller, item.object, 6, CardType::Creature)
}

/// The nightbound face, Wildsong Howler: "Whenever this creature enters or transforms into Wildsong Howler, look at the top six cards
/// of your library..." (CR 603.2, 701.20a, 701.27a): the look runs as the trigger resolves. Nightbound and the characteristics come
/// from the card's JSON.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_TRANSFORMS,
        look_at_the_top_six_for_a_creature,
        "Whenever this creature enters or transforms into Wildsong Howler, look at the top six cards of your library. You may reveal a creature card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
    )],
    ..oracle::WILDSONG_HOWLER
};

/// The daybound face, Howlpack Piper: "This spell can't be countered." is the core's, from the JSON. "{1}{G}, {T}: You may put a creature
/// card from your hand onto the battlefield. If it's a Wolf or Werewolf, untap this creature. Activate only as a sorcery." (CR 602.2,
/// 602.5d, 117.1a): sorcery speed, the {T} and mana in the cost.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{G}").and(TAP),
        put_a_creature_then_untap_if_wolf_or_werewolf,
        "{1}{G}, {T}: You may put a creature card from your hand onto the battlefield. If it's a Wolf or Werewolf, untap this creature. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    back: Some(&BACK),
    ..oracle::HOWLPACK_PIPER
};
