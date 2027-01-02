use cantrip_api::*;
use cantrip_mechanics::{effects, replacements};
use cantrip_oracle as oracle;

fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    replacements::make_replacement_this_turn(g, item)?;
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        replacements::uncast_creature_would_enter,
        replacements::exiled_instead_of_entering,
        "exiles a creature that wasn't cast",
    )
    .text("Until end of turn, if a creature would enter and it wasn't cast, exile it instead.")],
    ..oracle::HALLOWED_MOONLIGHT
};
