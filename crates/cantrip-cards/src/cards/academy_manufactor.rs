use cantrip_api::*;
use cantrip_mechanics::replacements::tokens_under_your_control;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "If you would create a Clue, Food, or Treasure token" (CR 614.1a): tokens you would create - the player who creates a
/// token is its owner and controller (CR 111.2) - that would be a Clue, a Food or a Treasure as created, a copy that is one
/// as well (CR 707.2). Artifact types are no words a text-changing effect changes.
fn you_would_create_a_clue_food_or_treasure(q: &dyn Query, me: &Asker, p: &Proposal) -> bool {
    tokens_under_your_control(q, me, p)
        && matches!(p, Proposal::TokenCreation(t) if {
            let chars = q.token_chars(t.token, t.copy);
            [Subtype::Clue, Subtype::Food, Subtype::Treasure].into_iter().any(|kind| chars.has_subtype(kind))
        })
}

/// "... instead create one of each" (CR 614.1a): the tokens asked for are never created (CR 614.6) - a predefined Clue
/// (CR 111.10f) is created in place of each, whatever it would have been: a Treasure, a Food, a token copy of a Food Clue
/// (Candy Trail) with its own abilities. It is the token under Manufactor's words (CR 612.4). What else the instruction
/// says of the tokens (tapped, attacking) still applies, as it does to the tokens made for them below.
fn a_clue_instead(q: &dyn Query, me: &Asker, p: &mut Proposal) {
    if let Proposal::TokenCreation(t) = p {
        t.token = q.card_id(&tokens::CLUE);
        t.copy = q.token_copy(t.token, me.source);
    }
}

/// "... one of each": with each Clue, a predefined Food and a predefined Treasure (CR 111.10b, 111.10a) in the same event
/// (`Plus::that_many`), so N tokens become N of each (the rulings) - a token of two of the kinds (a Food Clue) is still one
/// token, so one of each. They meet the other replacement effects not yet applied (CR 616.1f), a second Manufactor among
/// them - three times as many of each - but never this one again (CR 614.5). Making a Clue this way is not investigating
/// (the rulings): the tokens are only created.
fn and_a_food_and_a_treasure(q: &dyn Query, me: &Asker, t: &TokenCreation) -> Vec<Plus> {
    [&tokens::FOOD, &tokens::TREASURE]
        .into_iter()
        .map(|def| {
            let id = q.card_id(def);
            Plus::that_many(id, q.token_copy(id, me.source), t.count)
        })
        .collect()
}

pub static CARD: CardDef = CardDef {
    replacements: &[ReplacementDef {
        plus: Some(and_a_food_and_a_treasure),
        ..replacement(
            ReplacementKind::TokenCreation,
            you_would_create_a_clue_food_or_treasure,
            a_clue_instead,
            "creates one Clue, Food and Treasure token each instead",
        )
    }],
    ..oracle::ACADEMY_MANUFACTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE, &tokens::FOOD, &tokens::TREASURE];
