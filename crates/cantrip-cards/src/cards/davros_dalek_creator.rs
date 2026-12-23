use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// The 3/3 black Dalek artifact creature token with menace (CR 111.4, 702.111).
pub static DALEK: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Artifact, CardType::Creature]),
    power: Some(3),
    toughness: Some(3),
    keywords: Keywords::of(&[Keyword::Menace]),
    ..token!(Dalek)
};

/// "Faces a villainous choice - You draw a card, or that player discards a card" (CR 701.55a): the player facing it chooses, yes being
/// that Davros's controller draws and no that they discard. Both are offered always, a discard from an empty hand too (CR 701.55b).
static VILLAINOUS: Question = Question::new(
    "Villainous choice",
    "you draw a card, or that player discards a card?",
    "Davros, Dalek Creator's villainous choice",
    "You draw a card",
    "That player discards a card",
)
.no_default();

/// "lost 3 or more life this turn" (CR 119.3, 603.4): this opponent's life lost this turn, however much it also gained.
fn lost_three_or_more_life_this_turn(g: &dyn Query, player: PlayerId) -> bool {
    g.history().life_lost(player) >= 3
}

/// "At the beginning of your end step, create a 3/3 black Dalek artifact creature token with menace if an opponent lost 3 or more
/// life this turn. Then each opponent who lost 3 or more life this turn faces a villainous choice." (CR 701.7a, 701.55): the token is
/// made once however many opponents qualify, one who has left the game counting too (CR 800.4i). Then the qualifying opponents still
/// in the game choose, each choice carried out before the next player faces theirs, in turn order (CR 701.55d).
fn davros_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.state().opponents_ever(item.controller).any(|p| lost_three_or_more_life_this_turn(g, p)) {
        return Ok(());
    }
    tokens::create(g, item.controller, &DALEK, 1)?;
    g.end_sentence();
    let facing: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller && lost_three_or_more_life_this_turn(g, p)).collect();
    for player in facing {
        if effects::ask_may(g, player, item.object, Purpose::Ask(&VILLAINOUS))? {
            effects::draw(g, item, 1)?;
        } else {
            cantrip_mechanics::discard_chosen(g, player, item.object, 1)?;
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        davros_end_step,
        "At the beginning of your end step, create a 3/3 black Dalek artifact creature token with menace if an opponent lost 3 or more life this turn. Then each opponent who lost 3 or more life this turn faces a villainous choice — You draw a card, or that player discards a card.",
    )],
    ..oracle::DAVROS_DALEK_CREATOR
};

pub static EXTRA: &[&CardDef] = &[&DALEK];
