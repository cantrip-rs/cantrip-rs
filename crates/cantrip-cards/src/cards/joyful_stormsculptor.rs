use cantrip_api::*;
use cantrip_mechanics::{convoke, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create two 1/1 blue and red Elemental creature tokens" (CR 111.1), together.
fn create_two_elementals(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ELEMENTAL_1_1_BLUE_RED, 2)?;
    Ok(())
}

/// "Whenever you cast a spell that has convoke" (CR 601.2i, 702.51): printed on it or given to it, whether or not a creature was tapped
/// to pay for it.
fn you_cast_a_spell_that_has_convoke(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { spell, player, .. } if *player == me.controller && convoke::spell_has_convoke(q, *spell, *player) => Fired::PLAIN,
        _ => None,
    }
}

/// "This creature deals 1 damage to each opponent and each battle they protect" (CR 120.3, 310.9e): all of it at once.
fn ping_each_opponent_and_their_battles(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let battles = g.state().battlefield().iter().copied().filter(|&id| {
        g.chars(id).is(CardType::Battle) && g.obj(id).marks.protector.is_some_and(|protector| opponents.contains(&protector))
    });
    let hit: Vec<(ObjectId, Target, u32)> =
        opponents.iter().map(|&p| Target::Player(p)).chain(battles.map(Target::Object)).map(|target| (item.object, target, 1)).collect();
    g.damage_together(&hit);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, create_two_elementals, "When this creature enters, create two 1/1 blue and red Elemental creature tokens."),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_spell_that_has_convoke),
            ping_each_opponent_and_their_battles,
            "Whenever you cast a spell that has convoke, this creature deals 1 damage to each opponent and each battle they protect.",
        ),
    ],
    ..oracle::JOYFUL_STORMSCULPTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELEMENTAL_1_1_BLUE_RED];
