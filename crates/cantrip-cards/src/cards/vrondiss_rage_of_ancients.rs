use cantrip_api::*;
use cantrip_mechanics::effects::{ask_may, sacrifice_self};
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

const CREATE: Question = Question::new(
    "CreateToken",
    "create a 5/4 red and green Dragon Spirit token?",
    "It has \"When this token deals damage, sacrifice it.\"",
    "Create a Dragon Spirit",
    "Don't",
);
const PING: Question = Question::new("DamageItself", "have Vrondiss deal 1 damage to itself?", "", "Deal 1 damage", "Don't");

/// "When this token deals damage" (CR 603.2, 120.8): combat damage or not, to anything. Written `.once_per_batch()`: a token that
/// damages two creatures at once has dealt damage once (CR 603.2c).
fn this_deals_damage(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Damage { source: dealer, amount, .. } if *dealer == source && *amount > 0 => Fired::PLAIN,
        _ => None,
    }
}

/// The 5/4 red and green Dragon Spirit creature token Vrondiss makes (CR 111.1, 111.4).
static DRAGON_SPIRIT: CardDef = CardDef {
    colors: Some(ColorSet(ColorSet::of(Color::Red).0 | ColorSet::of(Color::Green).0)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(5),
    toughness: Some(4),
    abilities: &[triggered(when(EventMask::DAMAGE, this_deals_damage), sacrifice_self, "When this token deals damage, sacrifice it.").once_per_batch()],
    text: "When this token deals damage, sacrifice it.",
    ..token!(Dragon Spirit)
};

/// "you may create a 5/4 red and green Dragon Spirit creature token": chosen as it resolves (CR 603.5, 608.2d), though Vrondiss
/// has already left the battlefield (CR 113.7a).
fn may_create_a_dragon_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&CREATE))? {
        tokens::create(g, item.controller, &DRAGON_SPIRIT, 1)?;
    }
    Ok(())
}

/// "you may have Vrondiss deal 1 damage to itself" (CR 608.2d): not offered once Vrondiss has left the battlefield, where it
/// can't be dealt damage.
fn may_deal_one_to_itself(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.is_on_battlefield(item.object) && ask_may(g, item.controller, item.object, Purpose::Ask(&PING))? {
        g.damage(item.object, Target::Object(item.object), 1);
    }
    Ok(())
}

/// Damage from several sources at once, and several dice rolled at once, each trigger once (CR 603.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_TAKES_DAMAGE,
            may_create_a_dragon_spirit,
            "Enrage \u{2014} Whenever Vrondiss is dealt damage, you may create a 5/4 red and green Dragon Spirit creature token with \"When this token deals damage, sacrifice it.\"",
        ),
        triggered(
            when_asked(EventMask::DIE_ROLLED, triggers::you_roll_a_die),
            may_deal_one_to_itself,
            "Whenever you roll one or more dice, you may have Vrondiss deal 1 damage to itself.",
        )
        .once_per_batch(),
    ],
    ..oracle::VRONDISS_RAGE_OF_ANCIENTS
};

pub static EXTRA: &[&CardDef] = &[&DRAGON_SPIRIT];
