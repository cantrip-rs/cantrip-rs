use cantrip_api::*;
use cantrip_mechanics::{class, effects, spent, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this Class enters, create two tapped Treasure tokens." (CR 111.10a, 111.2): the two are made together, tapped.
fn two_tapped_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::TREASURE, 2)?;
    Ok(())
}

/// "Treasures you control have "{T}, Sacrifice this artifact: Add two mana of any one color."" at level 2 and up (CR 717.2a,
/// 604.1): every Treasure its controller controls, in layer 6, while this Class is level 2 or greater.
fn treasures_you_control_at_level_two(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let controller = q.controller(source);
    class::at_least(q.state(), source, 2)
        && so_far.has_subtype(q.words(source).subtype(Subtype::Treasure))
        && controller == q.controller(affected)
}

/// "Whenever you cast a spell, if mana from a Treasure was spent to cast it" (CR 603.2, 603.4), about that spell, whose mana value
/// the ability reads. Nothing changes a payment already made, so the "if" asked as it triggers is the one asked as it resolves.
fn you_cast_a_spell_with_treasure_mana(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    spent::you_cast_a_spell_with_mana_from_a_treasure(q, me, event)?;
    match event {
        Event::SpellCast { spell, .. } => Fired::about(Target::Object(*spell)),
        _ => None,
    }
}

/// "this Class deals damage equal to that spell's mana value to each opponent" (CR 120.3a): the spell is the trigger's subject,
/// and its mana value is read as the ability resolves.
fn damage_equal_to_the_spells_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let amount = g.mana_value(spell);
    if amount > 0 {
        effects::damage_each_opponent(g, item, amount);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, two_tapped_treasures, "When this Class enters, create two tapped Treasure tokens."),
        class::level_two("{1}{R}", "{1}{R}: Level 2"),
        class::level_three("{4}{R}", "{4}{R}: Level 3"),
        triggered(
            when_asked(EventMask::SPELL_CAST, you_cast_a_spell_with_treasure_mana),
            damage_equal_to_the_spells_mana_value,
            "Whenever you cast a spell, if mana from a Treasure was spent to cast it, this Class deals damage equal to that spell's mana value to each opponent.",
        )
        .only_if(class::level_at_least::<3>),
    ],
    statics: &[static_ability(
        Layer::Ability,
        treasures_you_control_at_level_two,
        statics::grant_delayed_ability,
        "Treasures you control have \"{T}, Sacrifice this artifact: Add two mana of any one color.\"",
    )],
    delayed: &[mana_ability(
        SACRIFICE_THIS.and(TAP),
        add_any_color(2),
        "{T}, Sacrifice this artifact: Add two mana of any one color.",
    )],
    mana_told_apart: ManaAsked::from(SourceKind::Treasure),
    ..oracle::ALCHEMISTS_TALENT
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
