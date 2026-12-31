use cantrip_api::*;
use cantrip_mechanics::{attach, protection, statics, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature has protection from black and from red." (CR 702.16a, 702.16g): both color words are read from this Aura's
/// own text (CR 612.2).
fn protection_from_black_and_red(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    protection::from_color::<{ Color::Black as u8 }>(view, source, chars);
    protection::from_color::<{ Color::Red as u8 }>(view, source, chars);
}

/// "Sacrifice this Aura: Enchanted creature and other creatures that share a creature type with it gain protection from black and
/// from red until end of turn." (CR 608.2h, 611.2c, 205.3m): the Aura has left, so the creature is the one it was attached to as
/// it last existed, and its types as it last existed if it has left too. The creatures are fixed as this resolves.
fn protect_the_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(enchanted) = g.last_attached_to(item.object) else { return Ok(()) };
    let types = g.chars(enchanted).subtypes;
    let colors = ColorSet(ColorSet::of(g.words(item.object).color(Color::Black)).0 | ColorSet::of(g.words(item.object).color(Color::Red)).0);
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && (id == enchanted || statics::shares_creature_type(types, g.chars(id).subtypes)))
        .collect();
    instruction(g, |g| {
        for &id in &creatures {
            g.add_effect(item.object, id, EffectKind::Protection(colors), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(Layer::Ability, attach::attached_object, protection_from_black_and_red, "Enchanted creature has protection from black and from red.")],
    abilities: &[ability(
        SACRIFICE_THIS,
        protect_the_type,
        "Sacrifice this Aura: Enchanted creature and other creatures that share a creature type with it gain protection from black and from red until end of turn.",
    )],
    ..oracle::CROWN_OF_AWE
};
