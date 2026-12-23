use cantrip_api::*;
use cantrip_mechanics::{attach, cost_reduction, effects, outlaw, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Spend this mana only to cast outlaw spells or activate abilities of outlaw sources" (CR 106.6, 700.12a, 602.2b): the outlaw
/// subtypes (Assassin, Mercenary, Pirate, Rogue, Warlock), on a spell as it is cast or an ability of any source, in any zone.
const OUTLAW_SPELLS_OR_ABILITIES: ManaRestriction =
    ManaRestriction::Subtypes(SubtypeSpells::of_any(&[Subtype::Assassin, Subtype::Mercenary, Subtype::Pirate, Subtype::Rogue, Subtype::Warlock]).or_abilities());

/// "Whenever you cast your first outlaw spell each turn": the first spell its controller has cast this turn that is an outlaw, the
/// Aura's controller's cast included (CR 603.2, 601.2i, 700.12a).
fn first_outlaw_spell_you_cast(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::you_cast_a_spell(q, me, event)?;
    let Event::SpellCast { spell, player, .. } = event else { return None };
    if cost_reduction::first_spell_you_cast_this_turn(q, *spell, *player, outlaw::is_outlaw) { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, first_outlaw_spell_you_cast),
        effects::draw_a_card_and_lose_1_life,
        "Whenever you cast your first outlaw spell each turn, you draw a card and you lose 1 life.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{T}: Add two mana of any one color. Spend this mana only to cast outlaw spells or activate abilities of outlaw sources.\"",
    )],
    delayed: &[mana_ability(
        TAP,
        add_any_color(2).only_for(OUTLAW_SPELLS_OR_ABILITIES),
        "{T}: Add two mana of any one color. Spend this mana only to cast outlaw spells or activate abilities of outlaw sources.",
    )],
    enchant: Some(targets::LAND),
    ..oracle::DISCREET_RETREAT
};
