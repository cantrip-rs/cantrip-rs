use cantrip_api::*;
use cantrip_mechanics::triggers::ward;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// "Another target creature you control gains protection from the card type of your choice until end of turn." (CR 702.16,
/// 611.2c, 205.2a): the type is chosen as this resolves, from every card type (`CardType::WORDS`), and nothing happens if the
/// creature is no longer a legal target (CR 608.2b). The protection is the one of the type (CR 702.16a), so the creature cannot
/// be blocked, targeted, dealt damage, enchanted or equipped by anything of that type.
fn protect_from_chosen_card_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let card = g.card_id(&CARD);
    let labels = (0..CardType::WORDS.len() as u8).map(|i| Label::Card(card, i)).collect();
    let chosen = choose::one_of(g, item.controller, item.object, labels)?;
    let Some(kind) = CardType::named(CardType::WORDS[chosen as usize]) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::ProtectionFromTypes(TypeSet::of(&[kind])), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<1>("Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)"),
        ability(
            TAP,
            protect_from_chosen_card_type,
            "{T}: Another target creature you control gains protection from the card type of your choice until end of turn. (It can't be blocked, targeted, dealt damage, enchanted, or equipped by anything of that type.)",
        )
        .targets(&[targets::OTHER_CREATURE_YOU_CONTROL]),
    ],
    labels: CardType::WORDS,
    ..oracle::PIPPIN_GUARD_OF_THE_CITADEL
};
