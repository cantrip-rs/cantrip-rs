use cantrip_api::*;
use cantrip_mechanics::{effects, permanents_with_subtype_you_control, tokens, triggers};
use cantrip_oracle as oracle;

const SACRIFICE: Question = Question::new(
    "SacrificeAjanisLastStand",
    "sacrifice this enchantment?",
    "If you do, create a 4/4 white Avatar creature token with flying",
    "Sacrifice this enchantment",
    "Don't sacrifice",
);

/// The 4/4 white Avatar creature token with flying (CR 111.4). Ajani's Last Stand makes it, from either of its abilities.
pub static AVATAR: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(4),
    toughness: Some(4),
    keywords: Keywords::of(&[Keyword::Flying]),
    text: "Flying",
    ..token!(Avatar)
};

/// "Whenever a creature or planeswalker you control dies, you may sacrifice this enchantment. If you do, create a 4/4 white Avatar
/// creature token with flying" (CR 701.21, 603.2). The choice is asked as the ability resolves; nothing is asked when this
/// enchantment cannot be sacrificed.
fn may_sacrifice_for_avatar(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !g.can_sacrifice(you, item.object) || !effects::ask_may(g, you, item.object, Purpose::Ask(&SACRIFICE))? {
        return Ok(());
    }
    if !g.sacrifice(you, &[item.object]).is_empty() {
        tokens::create(g, you, &AVATAR, 1)?;
    }
    Ok(())
}

/// "If you control a Plains" (CR 603.4): counted as the permanents you control read through the layers, lands included. The word
/// Plains is read from the card's own text (CR 612), so a text-changing effect on this enchantment changes the word it looks for.
fn you_control_a_plains(q: &dyn Query, source: ObjectId, you: PlayerId) -> bool {
    permanents_with_subtype_you_control(q, you, q.words(source).subtype(Subtype::Plains)) > 0
}

/// "When a spell or ability an opponent controls causes you to discard this card, if you control a Plains" (CR 603.4): the
/// Plains is checked when the trigger would go on the stack, here, and again as it resolves. You are the player who discarded
/// the card, its controller while it is in the graveyard.
fn an_opponent_makes_you_discard_this_with_a_plains(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    if !you_control_a_plains(q, source, q.controller(source)) {
        return None;
    }
    triggers::an_opponent_makes_you_discard_this(q, source, event)
}

/// The same discard trigger's effect: the Plains is checked again as it resolves, and a 4/4 Avatar is created.
fn create_an_avatar_if_you_control_a_plains(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if permanents_with_subtype_you_control(g, you, g.words(item.object).subtype(Subtype::Plains)) == 0 {
        return Ok(());
    }
    tokens::create(g, you, &AVATAR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::of_types_you_control_dies::<{ triggers::types::CREATURE_OR_PLANESWALKER }>),
            may_sacrifice_for_avatar,
            "Whenever a creature or planeswalker you control dies, you may sacrifice this enchantment. If you do, create a 4/4 white Avatar creature token with flying.",
        ),
        triggered(
            when(EventMask::DISCARDED, an_opponent_makes_you_discard_this_with_a_plains),
            create_an_avatar_if_you_control_a_plains,
            "When a spell or ability an opponent controls causes you to discard this card, if you control a Plains, create a 4/4 white Avatar creature token with flying.",
        )
        .functions_in(WHERE_A_DISCARD_ENDS),
    ],
    ..oracle::AJANIS_LAST_STAND
};

pub static EXTRA: &[&CardDef] = &[&AVATAR];
