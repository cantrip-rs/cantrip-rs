use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Surveil 1." (CR 701.25a).
fn surveil_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::surveil(g, item, 1)
}

/// "Investigate." (CR 701.16a): once per batch of creature cards that arrive together (CR 603.2c).
fn investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::investigate(g, item.controller)
}

/// A Clue (CR 111.10f, 701.21a): any Clue artifact the controller can sacrifice.
fn clue(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).has_subtype(Subtype::Clue)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_YOUR_UPKEEP,
            surveil_1,
            "When this creature enters and at the beginning of your upkeep, surveil 1.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_cards_put_into_your_graveyard_from_your_library),
            investigate,
            "Whenever one or more creature cards are put into your graveyard from your library, investigate.",
        )
        .once_per_batch(),
        // It returns this card from its owner's graveyard, so it functions only there (CR 113.6m).
        ability(
            cost("{2}").and(sacrifice(1, clue)),
            effects::return_this_to_hand,
            "{2}, Sacrifice a Clue: Return this card from your graveyard to your hand.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::UNSHAKABLE_TAIL
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
