use cantrip_api::*;
use cantrip_mechanics::{effects, enduring};
use cantrip_oracle as oracle;

/// "When Princess Yue dies, if she was a nonland creature" (CR 603.4, 603.10a): judged on what she last was on the battlefield, so the
/// land she returned as does not trigger, nor does a Princess Yue that had become a land creature.
fn dies_as_a_nonland_creature(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    enduring::dies_as_a_creature(q, source, event).filter(|_| !q.chars(source).is(CardType::Land))
}

/// "She's a land named Moon. She gains '{T}: Add {C}.' (She's still legendary.)": what she returns as, from the moment she enters
/// (CR 614.12). She is no longer a creature and keeps her other abilities, so the Moon can also scry.
static AS_MOON: EntersAs = EntersAs { tapped: true, name: Some("Moon"), types: Some(TypeSet::of(&[CardType::Land])), abilities: &[0], ..EntersAs::NONE };

/// "Return this card to the battlefield tapped under your control": under the control of the ability's controller, not her owner's. A
/// token has ceased to exist and is not found (CR 111.7, 400.7). Each card of a merged permanent returns, together (CR 731.3c).
fn return_as_moon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId)> = g.found_all_after_move(item.object).into_iter().map(|c| (c, item.controller)).collect();
    if !cards.is_empty() {
        g.put_all_onto_battlefield_becoming(&cards, item, &AS_MOON, &[])?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::ZONE_CHANGE, dies_as_a_nonland_creature),
            return_as_moon,
            "When Princess Yue dies, if she was a nonland creature, return this card to the battlefield tapped under your control. She's a land named Moon. She gains \"{T}: Add {C}.\"",
        ),
        ability(TAP, effects::scry_two, "{T}: Scry 2."),
    ],
    delayed: &[mana_ability(TAP, add(Mana::C), "{T}: Add {C}.")],
    ..oracle::PRINCESS_YUE
};
