use cantrip_api::*;
use cantrip_mechanics::{class, effects, replacements::tokens_under_your_control, tokens, top_of_library, triggers};
use cantrip_oracle as oracle;

/// A 3/3 blue Shark creature token (CR 111.4), Fisher's Talent's level 2.
pub static SHARK: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Blue)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    ..token!(Shark)
};

const REVEAL: Question = Question::new(
    "RevealLandForAFish",
    "reveal it?",
    "Only a land card is revealed. Revealing one creates a 1/1 blue Fish creature token",
    "Reveal it",
    "Don't",
);

/// "At the beginning of your upkeep, look at the top card of your library. You may reveal it if it's a land card. Create a
/// 1/1 blue Fish creature token if you revealed it this way. Then draw a card." (CR 701.20a, 701.20e, 111.1, 121.1): the card
/// is looked at whatever it is and stays on top; the question is asked whatever it is, so that it tells the other seats nothing
/// (CR 400.2), and a yes to a card that is no land does nothing. The draw happens either way.
fn look_may_reveal_a_land_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if let Some(&top) = top_of_library(g, you, 1).first() {
        g.look_at(you, &[top]);
        if effects::ask_may(g, you, item.object, Purpose::Ask(&REVEAL))? && g.chars(top).is(CardType::Land) {
            g.reveal(you, &[top]);
            g.end_sentence();
            tokens::create(g, you, &tokens::FISH, 1)?;
        }
    }
    g.end_sentence();
    effects::draw(g, item, 1)
}

/// "If you would create a [subtype] token" (CR 111.2, 614.1a): a token created under your control that is the subtype as it
/// would be created, the word read through this Class's text (CR 612), at the level that has the ability (CR 717.2a).
fn would_create(q: &dyn Query, asker: &Asker, proposal: &Proposal, subtype: Subtype, level: u8) -> bool {
    let word = q.words(asker.source).subtype(subtype);
    class::at_least(q.state(), asker.source, level)
        && tokens_under_your_control(q, asker, proposal)
        && matches!(proposal, Proposal::TokenCreation(t) if q.token_chars(t.token, t.copy).has_subtype(word))
}

fn would_create_a_fish(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    would_create(q, asker, proposal, Subtype::Fish, 2)
}

fn would_create_a_shark(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    would_create(q, asker, proposal, Subtype::Shark, 3)
}

/// "... create a [token] instead" (CR 614.1a): the same number of a token of this card's words (CR 612.4), none of the replaced
/// token's characteristics (the ruling); what else the effect said, such as tapped or attacking, stays with the creation.
fn instead(q: &dyn Query, me: &Asker, p: &mut Proposal, token: &'static CardDef) {
    if let Proposal::TokenCreation(t) = p {
        t.token = q.card_id(token);
        t.copy = q.token_copy(t.token, me.source);
    }
}

fn a_shark_instead(q: &dyn Query, me: &Asker, p: &mut Proposal) {
    instead(q, me, p, &SHARK);
}

fn an_octopus_instead(q: &dyn Query, me: &Asker, p: &mut Proposal) {
    instead(q, me, p, &tokens::OCTOPUS);
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            look_may_reveal_a_land_then_draw,
            "At the beginning of your upkeep, look at the top card of your library. You may reveal it if it's a land card. Create a 1/1 blue Fish creature token if you revealed it this way. Then draw a card.",
        ),
        class::level_two("{G}{U}", "{G}{U}: Level 2"),
        class::level_three("{2}{G}{U}", "{2}{G}{U}: Level 3"),
    ],
    replacements: &[
        replacement(ReplacementKind::TokenCreation, would_create_a_fish, a_shark_instead, "creates 3/3 blue Shark creature tokens instead"),
        replacement(ReplacementKind::TokenCreation, would_create_a_shark, an_octopus_instead, "creates 8/8 blue Octopus creature tokens instead"),
    ],
    ..oracle::FISHERS_TALENT
};

pub static EXTRA: &[&CardDef] = &[&tokens::FISH, &SHARK, &tokens::OCTOPUS];
