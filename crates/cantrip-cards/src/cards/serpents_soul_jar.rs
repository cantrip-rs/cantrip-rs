use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

/// "Whenever an Elf you control dies" (CR 700.4, 603.10a), about it, so that "it" finds the card it became (CR 400.7e).
fn an_elf_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, .. } = event else { return None };
    triggers::of_subtype_you_control_dies::<{ lands::sub(Subtype::Elf) }>(q, me, event)?;
    Fired::about(Target::Object(*old))
}

/// "Until end of turn, you may cast a creature spell from among cards exiled with this artifact." (CR 607.2a, 611.2c,
/// 601.3e): one spell for each activation, cast when it normally could be.
fn may_cast_a_creature_spell_from_the_jar(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let grant = PlayGrant { expiry: Expiry::EndOfTurn, spells: SpellsAllowed::Creature, ..PlayGrant::CAST };
    g.allow_play_exiled_with(g.linked(item), item.controller, grant, true);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(when_asked(EventMask::ZONE_CHANGE, an_elf_you_control_dies), effects::exile_what_it_became_with_this, "Whenever an Elf you control dies, exile it."),
        ability(
            cost("{T}").and(life(2)),
            may_cast_a_creature_spell_from_the_jar,
            "{T}, Pay 2 life: Until end of turn, you may cast a creature spell from among cards exiled with this artifact.",
        ),
    ],
    ..oracle::SERPENTS_SOUL_JAR
};
