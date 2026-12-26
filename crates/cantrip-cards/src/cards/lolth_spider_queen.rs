use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// The 2/1 black Spider creature token with reach and menace.
static SPIDER: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Reach, Keyword::Menace]),
    ..token!(Spider)
};

/// −3: "Create two 2/1 black Spider creature tokens with reach and menace." (CR 111.1.)
fn create_two_spiders(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SPIDER, 2)?;
    Ok(())
}

/// −8: "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

/// "Whenever an opponent is dealt combat damage by one or more creatures you control, if that player lost less than 8 life this
/// turn" (CR 510.2, 603.2c, 603.4): the damage dealt to one player at once is one event (`when_dealt_damage`). The ability triggers
/// as the damage is dealt, before the life it costs is lost (CR 120.4b), so that life is counted only as the ability resolves.
fn opponent_by_your_creatures_who_lost_less_than_8(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    let Target::Player(player) = dealt.target else { return false };
    dealt.combat
        && dealt.controller == me.controller
        && dealt.chars(q).is(CardType::Creature)
        && q.state().opponents(me.controller).any(|opponent| opponent == player)
        && q.history().life_lost(player) < 8
}

/// "They lose life equal to the difference" (CR 608.2h, 119.3): between 8 and the life that player has lost this turn by now, and
/// nothing once that is 8 or more (CR 603.4).
fn lose_life_up_to_8(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let lost = g.history().life_lost(player);
    if lost < 8 {
        g.lose_life(player, 8 - lost as i32);
    }
    Ok(())
}

pub static EMBLEM: CardDef = CardDef {
    name: "Lolth, Spider Queen emblem",
    has_cost: false,
    abilities: &[triggered(
        when_dealt_damage(opponent_by_your_creatures_who_lost_less_than_8),
        lose_life_up_to_8,
        "Whenever an opponent is dealt combat damage by one or more creatures you control, if that player lost less than 8 life this turn, they lose life equal to the difference.",
    )],
    text: "Whenever an opponent is dealt combat damage by one or more creatures you control, if that player lost less than 8 life this turn, they lose life equal to the difference.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_YOU_CONTROL_DIES,
            effects::put_loyalty_counter_on_this,
            "Whenever a creature you control dies, put a loyalty counter on Lolth.",
        ),
        ability(loyalty(0), effects::draw_a_card_and_lose_1_life, "0: You draw a card and you lose 1 life."),
        ability(loyalty(-3), create_two_spiders, "\u{2212}3: Create two 2/1 black Spider creature tokens with reach and menace."),
        ability(
            loyalty(-8),
            emblem,
            "\u{2212}8: You get an emblem with \"Whenever an opponent is dealt combat damage by one or more creatures you control, if that player lost less than 8 life this turn, they lose life equal to the difference.\"",
        ),
    ],
    ..oracle::LOLTH_SPIDER_QUEEN
};

pub static EXTRA: &[&CardDef] = &[&SPIDER, &EMBLEM];
