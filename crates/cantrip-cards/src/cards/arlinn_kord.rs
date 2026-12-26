use cantrip_api::*;
use cantrip_mechanics::{effects, pump, statics, targets, tokens};
use cantrip_oracle as oracle;

/// "Until end of turn, up to one target creature gets +2/+2 and gains vigilance and haste." (CR 611.2a): one instruction.
fn send_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        pump(g, item.object, creature, 2, 2);
        g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Vigilance, Keyword::Haste])), Duration::EndOfTurn);
    });
    Ok(())
}

/// "Create a 2/2 green Wolf creature token. Transform Arlinn Kord." (CR 701.27a).
fn wolf_and_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_a_wolf(g, item)?;
    effects::transform_self(g, item)
}

/// "Arlinn deals 3 damage to any target. Transform Arlinn." (CR 701.27a).
fn bite_and_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<3>(g, item)?;
    effects::transform_self(g, item)
}

/// "... have haste and '{T}: This creature deals damage equal to its power to any target.'" (CR 613.1f, 113.7): the ability is each
/// creature's own.
fn have_haste_and_the_ability(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_haste(view, source, chars);
    statics::grant_delayed_ability(view, source, chars);
}

pub static EMBLEM: CardDef = CardDef {
    name: "Arlinn, Embraced by the Moon emblem",
    has_cost: false,
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creatures,
        have_haste_and_the_ability,
        "Creatures you control have haste and '{T}: This creature deals damage equal to its power to any target.'",
    )],
    delayed: &[ability(
        TAP,
        effects::this_deals_damage_equal_to_its_power_to_first_target,
        "{T}: This creature deals damage equal to its power to any target.",
    )
    .targets(&[targets::ANY])],
    text: "Creatures you control have haste and '{T}: This creature deals damage equal to its power to any target.'",
    ..CardDef::BLANK
};

/// "You get an emblem with ..." (CR 114.2).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Trample]).0 }>,
            "+1: Creatures you control get +1/+1 and gain trample until end of turn.",
        ),
        ability(loyalty(-1), bite_and_transform, "\u{2212}1: Arlinn deals 3 damage to any target. Transform Arlinn.").targets(&[targets::ANY]),
        ability(
            loyalty(-6),
            emblem,
            "\u{2212}6: You get an emblem with \"Creatures you control have haste and '{T}: This creature deals damage equal to its power to any target.'\"",
        ),
    ],
    ..oracle::ARLINN_EMBRACED_BY_THE_MOON
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), send_out, "+1: Until end of turn, up to one target creature gets +2/+2 and gains vigilance and haste.")
            .targets(&[targets::CREATURE.optional()]),
        ability(loyalty(0), wolf_and_transform, "0: Create a 2/2 green Wolf creature token. Transform Arlinn Kord."),
    ],
    back: Some(&BACK),
    ..oracle::ARLINN_KORD
};

pub static EXTRA: &[&CardDef] = &[&EMBLEM, &tokens::WOLF];
