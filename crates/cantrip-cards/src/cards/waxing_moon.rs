use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Transform up to one target Werewolf you control. Creatures you control gain trample until end of turn" (CR 701.27a, 611.2c):
/// with no target the creatures gain trample all the same; with its one target illegal the spell doesn't resolve (CR 608.2b, the
/// ruling). The creatures are those its controller has as it gets to the second sentence, the transformed Werewolf among them.
fn transform_then_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(werewolf) = targets::object(g, item, 0) {
        g.transform(werewolf)?;
    }
    g.end_sentence();
    effects::creatures_you_control_gain(g, item, &[Keyword::Trample]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Werewolf) }>).between(0, 1)], transform_then_trample),
    ..oracle::WAXING_MOON
};
