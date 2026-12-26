use cantrip_api::*;
use cantrip_mechanics::{effects, exile_this_then_return_it_transformed, triggers};
use cantrip_oracle as oracle;

/// The 1/1 black Rat Rogue creature token (CR 111.4).
static RAT_ROGUE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Rat Rogue)
};

pub static EXTRA: &[&CardDef] = &[&RAT_ROGUE];

/// "Each opponent creates a 1/1 black Rat Rogue creature token" (CR 101.4, 111.2): the opponents still in the game (CR 800.4a), each
/// the owner of their own, all entering together.
fn each_opponent_creates_a_rat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rat = g.card_id(&RAT_ROGUE);
    let rats: Vec<(CardId, PlayerId)> = g.state().apnap().filter(|&p| g.state().opponents(item.controller).any(|o| o == p)).map(|p| (rat, p)).collect();
    g.create_tokens_together(&rats)?;
    Ok(())
}

/// "Gain control of all Rat tokens" (CR 611.2c, 611.2a): every token on the battlefield with the creature type Rat as the ability
/// resolves, whoever controls or made it, and for good.
fn gain_control_of_all_rat_tokens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rat = g.words(item.object).subtype(Subtype::Rat);
    let rats: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.obj(id).token && g.chars(id).has_subtype(rat)).collect();
    g.gain_control_of_all(item.object, &rats, item.controller, Duration::Indefinite);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, gain_control_of_all_rat_tokens, "When this creature enters, gain control of all Rat tokens."),
        triggered(
            triggers::THIS_ATTACKS,
            effects::may_sacrifice_another_creature_to_draw,
            "Whenever this creature attacks, you may sacrifice another creature. If you do, draw a card.",
        ),
    ],
    ..oracle::ECHO_OF_DEATHS_WAIL
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, each_opponent_creates_a_rat, "I, II \u{2014} Each opponent creates a 1/1 black Rat Rogue creature token."),
        chapter(2, each_opponent_creates_a_rat, "I, II \u{2014} Each opponent creates a 1/1 black Rat Rogue creature token."),
        chapter(3, exile_this_then_return_it_transformed, "III \u{2014} Exile this Saga, then return it to the battlefield transformed under your control."),
    ],
    back: Some(&BACK),
    ..oracle::TRIBUTE_TO_HOROBI
};
