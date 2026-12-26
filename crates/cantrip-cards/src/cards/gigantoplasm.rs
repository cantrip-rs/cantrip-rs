use cantrip_api::*;
use cantrip_mechanics::copy;
use cantrip_oracle as oracle;

/// "This creature has base power and toughness X/X": with no duration, for as long as it stays on the battlefield (CR 611.2a, 613.4b). No
/// copiable value: a copy of this creature has the copied creature's own size (the ruling).
fn has_base_size_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = item.x as i32;
    g.add_effect(item.object, item.object, EffectKind::SetPt(x, x), Duration::Indefinite);
    Ok(())
}

/// The ability the copy's exception adds (CR 707.9a).
pub static EXCEPTION: CardDef = CardDef {
    name: "Gigantoplasm (copy exception)",
    abilities: &[ability(cost("{X}"), has_base_size_x, "{X}: This creature has base power and toughness X/X.")],
    ..CardDef::BLANK
};

/// "You may have this creature enter as a copy of any creature on the battlefield, except it has [the exception's ability]" (CR 614.1c,
/// 707.2, 707.9a): a choice, not a target (CR 608.2d).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    copy::enter_as_copy(g, entry, |c| c.is(CardType::Creature), |q, copy| copy.with_ability(AbilityRef { card: q.card_id(&EXCEPTION), index: 0 }))
}

pub static CARD: CardDef = CardDef { enters_as_copy: Some(enter_as_copy), ..oracle::GIGANTOPLASM };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
