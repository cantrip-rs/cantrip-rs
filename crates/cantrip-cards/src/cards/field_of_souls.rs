use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a nontoken creature is put into your graveyard from the battlefield" (CR 603.10a, 111.7): a creature that was not a
/// token, as it left the battlefield, going to the graveyard of this enchantment's controller, who is its owner whoever controlled it.
/// The subject is that creature.
fn nontoken_creature_put_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let creature = triggers::dying_into_your_graveyard(q, me, event, |q, old| !q.obj(old).token && q.chars(old).is(CardType::Creature))?;
    Fired::about(Target::Object(creature))
}

const TRIGGER: Trigger = when_asked(EventMask::ZONE_CHANGE, nontoken_creature_put_into_your_graveyard);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        TRIGGER,
        tokens::create_a_white_flying_spirit,
        "Whenever a nontoken creature is put into your graveyard from the battlefield, create a 1/1 white Spirit creature token with flying.",
    )],
    ..oracle::FIELD_OF_SOULS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
