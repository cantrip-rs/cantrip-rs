use cantrip_api::*;
use cantrip_mechanics::history;
use cantrip_oracle as oracle;

const COPY_INSTEAD: Question = Question::new(
    "CreateCopiesOfACreature",
    "create copies of a creature instead?",
    "You choose the creature next. The tokens you would create are that many tokens that are copies of it",
    "Create copies",
    "Create the tokens",
);

fn creatures_other_than_this(q: &dyn Query, me: &Asker) -> Vec<ObjectId> {
    q.state().battlefield().iter().copied().filter(|&id| id != me.source && q.chars(id).is(CardType::Creature)).collect()
}

fn first_tokens_you_would_create_on_your_turn(q: &dyn Query, me: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::TokenCreation(t) if t.controller == me.controller)
        && q.state().turn.active == me.controller
        && !history::created_a_token_this_turn(q, me.controller)
        && !creatures_other_than_this(q, me).is_empty()
}

fn copies_of_that_creature(q: &dyn Query, _: &Asker, creature: ObjectId, creation: &mut TokenCreation) {
    let values = q.copiable_values(creature);
    creation.token = values.card;
    creation.copy = Some(values);
}

/// "The first time you would create one or more tokens during each of your turns, you may instead choose a creature other than Esix and
/// create that many tokens that are copies of that creature" (CR 614.1a, 111.1): the choice is made as the tokens would be created, of
/// any player's creature, and the tokens enter as the copies, so that their own enters abilities see them so (CR 707.2). Declining
/// uses the turn's first time up, as does a token created earlier in the turn, before Esix was there.
pub static CARD: CardDef = CardDef {
    replacements: &[chosen_tokens(
        first_tokens_you_would_create_on_your_turn,
        ReplacementChosen { among: creatures_other_than_this, apply: copies_of_that_creature },
        "creates that many tokens that are copies of a creature of your choice instead",
    )
    .optional(&COPY_INSTEAD)],
    ..oracle::ESIX_FRACTAL_BLOOM
};
