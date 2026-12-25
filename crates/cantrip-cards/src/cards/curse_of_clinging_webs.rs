use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a nontoken creature enchanted player controls dies" (CR 700.4, 603.10a): judged as it last was on the battlefield, under
/// that player's control whoever owns it. The ability is about that creature ("it").
const NONTOKEN_CREATURE_ENCHANTED_PLAYER_CONTROLS_DIES: Trigger = when(EventMask::ZONE_CHANGE, |q, source, event| {
    let creature = triggers::dying(q, source, triggers::Which::A, event, |q, old| {
        !q.obj(old).token && q.chars(old).is(CardType::Creature) && q.obj(source).attached_player == Some(q.controller(old))
    })?;
    Fired::about(Target::Object(creature))
});

/// "Exile it and you create a 1/2 green Spider creature token with reach" (CR 111.1, 400.7e): the dying creature, as it became in
/// the graveyard, is exiled if it is still there, and the Curse's controller gets the Spider either way.
fn exile_it_and_make_a_spider(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object() {
        effects::exile_what_it_became(g, creature);
    }
    let spider = g.card_id(&tokens::SPIDER_1_2);
    g.create_tokens(spider, item.controller, 1, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        NONTOKEN_CREATURE_ENCHANTED_PLAYER_CONTROLS_DIES,
        exile_it_and_make_a_spider,
        "Whenever a nontoken creature enchanted player controls dies, exile it and you create a 1/2 green Spider creature token with reach.",
    )],
    enchant: Some(targets::PLAYER),
    ..oracle::CURSE_OF_CLINGING_WEBS
};

pub static EXTRA: &[&CardDef] = &[&tokens::SPIDER_1_2];
