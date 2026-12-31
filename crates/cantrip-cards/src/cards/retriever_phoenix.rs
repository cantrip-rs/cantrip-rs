use cantrip_api::*;
use cantrip_mechanics::{learn, triggers};
use cantrip_oracle as oracle;

static RETURN: Question = Question::new(
    "ReturnInsteadOfLearning",
    "return {source} from your graveyard to the battlefield instead of learning?",
    "If you don't, you learn as you would",
    "Return it",
    "Learn",
);

/// "If you would learn" (CR 701.48a): asked while this card is in its owner's graveyard, whose learning it is.
fn you_would_learn(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Learn(l) if l.player == asker.controller)
}

fn instead_of_learning(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Learn(l) = proposal {
        l.replaced = true;
    }
}

fn return_this_card(g: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    let _ = g.put_onto_battlefield(asker.source, asker.controller, false);
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, learn::learn, "When this creature enters, if you cast it, learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)")
        .condition(triggers::if_you_cast_it)],
    replacements: &[replacement(ReplacementKind::Learn, you_would_learn, instead_of_learning, "may return this card to the battlefield instead")
        .then(return_this_card)
        .optional(&RETURN)
        .in_graveyard()],
    ..oracle::RETRIEVER_PHOENIX
};
