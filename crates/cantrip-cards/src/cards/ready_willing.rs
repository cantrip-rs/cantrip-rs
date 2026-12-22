use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Creatures you control gain indestructible until end of turn. Untap each creature you control." (CR 611.2c, 702.12, 701.26a):
/// the creatures controlled as it resolves, untapped together.
fn ready(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>(g, item)?;
    g.untap_together(&creatures);
    Ok(())
}

pub static READY: CardDef = CardDef {
    spell: spell(&[], ready),
    ..oracle::READY
};

/// "Creatures you control gain deathtouch and lifelink until end of turn." (CR 611.2c, 702.2, 702.15).
pub static WILLING: CardDef = CardDef {
    spell: spell(&[], effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch, Keyword::Lifelink]).0 }>),
    ..oracle::WILLING
};

/// "Fuse (You may cast one or both halves of this card from your hand.)" (CR 702.102).
pub static CARD: CardDef = CardDef {
    split: Some((&READY, &WILLING)),
    fuse: true,
    ..oracle::READY_WILLING
};

pub static EXTRA: &[&CardDef] = &[&READY, &WILLING];
