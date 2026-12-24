use cantrip_api::*;
use cantrip_mechanics::{convert, delayed, effects, hand, living_metal::LIVING_METAL, more_than_meets_the_eye, triggers};
use cantrip_oracle as oracle;

/// "You may put an artifact creature card from your hand onto the battlefield tapped and attacking. If you do, convert Ultra Magnus at
/// end of combat" (CR 508.4, 603.7a): the delayed ability is made only when a card was put there.
fn put_attacker_and_convert_later(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let put = hand::may_put_onto_battlefield_attacking(g, item.controller, item.object, |g, card| {
        let chars = g.chars(card);
        chars.is(CardType::Artifact) && chars.is(CardType::Creature)
    })?;
    if put.is_some() { delayed::at_end_of_combat_about_this(g, item) } else { Ok(()) }
}

/// "Attacking creatures you control gain indestructible until end of turn. If those creatures have total power 8 or greater, convert
/// Ultra Magnus" (CR 611.2c, 608.2c): the creatures attacking as the ability resolves, however they came to, their power read then.
fn protect_attackers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attackers: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.is_attacking(id) && g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for &id in &attackers {
            effects::gain_until_end_of_turn(g, item.object, id, Keyword::Indestructible);
        }
    });
    let power: i32 = attackers.iter().map(|&id| g.chars(id).power.unwrap_or(0)).sum();
    if power >= 8 { convert::convert_self(g, item) } else { Ok(()) }
}

pub static BACK: CardDef = CardDef {
    statics: &[LIVING_METAL],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        protect_attackers,
        "Formidable \u{2014} Whenever Ultra Magnus attacks, attacking creatures you control gain indestructible until end of turn. If those creatures have total power 8 or greater, convert Ultra Magnus.",
    )],
    ..oracle::ULTRA_MAGNUS_ARMORED_CARRIER
};

pub static CARD: CardDef = CardDef {
    ways: &[more_than_meets_the_eye::way(mana("{2}{R}{G}{W}"), "More Than Meets the Eye {2}{R}{G}{W} (You may cast this card converted for {2}{R}{G}{W}.)")],
    abilities: &[
        triggers::ward::<2>("Ward {2}"),
        triggered(
            triggers::THIS_ATTACKS,
            put_attacker_and_convert_later,
            "Whenever Ultra Magnus attacks, you may put an artifact creature card from your hand onto the battlefield tapped and attacking. If you do, convert Ultra Magnus at end of combat.",
        ),
    ],
    delayed: &[delayed_trigger(convert::convert_self, "If you do, convert Ultra Magnus at end of combat.")],
    back: Some(&BACK),
    ..oracle::ULTRA_MAGNUS_TACTICIAN
};
