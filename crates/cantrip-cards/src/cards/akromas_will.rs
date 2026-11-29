use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "If you control a commander as you cast this spell" (CR 903.3d, 601.2b, 700.2a): a permanent on the battlefield that is a
/// commander, under the caster's control - whoever owns it. A commander in the command zone is not controlled, and a copy
/// of one is no commander (CR 707.2); `permanents_of` is the battlefield alone. Read once, as the modes are chosen.
fn controls_a_commander(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| q.obj(id).commander)
}

/// "Creatures you control gain lifelink, indestructible, and protection from each color until end of turn." (CR 611.2c,
/// 702.15, 702.12, 702.16): one instruction on the creatures the caster controls as the mode resolves, no creature that
/// enters later gaining anything. "Protection from each color" is protection from white, from blue, from black, from red
/// and from green (CR 702.16h); colorless is not a color (CR 105.2c).
fn lifelink_indestructible_protection(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let each_color = Color::ALL.into_iter().fold(ColorSet::NONE, ColorSet::with);
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords::of(&[Keyword::Lifelink, Keyword::Indestructible])), Duration::EndOfTurn);
            g.add_effect(item.object, id, EffectKind::Protection(each_color), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// "Choose one. If you control a commander as you cast this spell, you may choose both instead." (CR 601.2b, 700.2): one
/// mode, or either or both while the condition holds as the modes are chosen. Both run in printed order (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying, Keyword::Vigilance, Keyword::DoubleStrike]).0 }>,
        "Creatures you control gain flying, vigilance, and double strike until end of turn.",
    ),
    mode(lifelink_indestructible_protection, "Creatures you control gain lifelink, indestructible, and protection from each color until end of turn."),
])
.up_to_if(controls_a_commander, 2);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ..oracle::AKROMAS_WILL
};
