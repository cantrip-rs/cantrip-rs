use cantrip_api::*;
use cantrip_mechanics::{effects, spent, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Exile up to one target card from a graveyard. If an artifact card was exiled this way, create a Treasure token." (CR 701.13, 111.10a):
/// a Treasure only if the card really was exiled and was an artifact card in the graveyard.
fn exile_card_and_make_a_treasure_if_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let artifact = g.chars(card).is(CardType::Artifact);
    if !g.exile_all(&[card]).is_empty() && artifact {
        tokens::create_treasure(g, item.controller)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ATTACKS,
            exile_card_and_make_a_treasure_if_artifact,
            "Whenever Mastermind Plum attacks, exile up to one target card from a graveyard. If an artifact card was exiled this way, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
        )
        .targets(&[targets::CARD_IN_A_GRAVEYARD.optional()]),
        // "Whenever you cast a spell, if mana from a Treasure was spent to cast it, you draw a card and you lose 1 life": the spent
        // mana is read from the payment's history (CR 603.4), as Smaug, Wicked Worm prints it.
        triggered(
            when_asked(EventMask::SPELL_CAST, spent::you_cast_a_spell_with_mana_from_a_treasure),
            effects::draw_a_card_and_lose_1_life,
            "Whenever you cast a spell, if mana from a Treasure was spent to cast it, you draw a card and you lose 1 life.",
        ),
    ],
    mana_told_apart: ManaAsked::from(SourceKind::Treasure),
    ..oracle::MASTERMIND_PLUM
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
