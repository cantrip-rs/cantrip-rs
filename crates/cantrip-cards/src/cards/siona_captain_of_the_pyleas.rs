use cantrip_api::*;
use cantrip_mechanics::{library, tokens, triggers};
use cantrip_oracle as oracle;

/// "Look at the top seven cards of your library. You may reveal an Aura card from among them and put it into your hand. Put the
/// rest on the bottom of your library in a random order" (CR 401.4, 701.20). With no Aura among them the player still
/// sees the cards, and can take none.
fn look_for_an_aura(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::look_at_top(
        g,
        item.controller,
        item.object,
        7,
        (0, 1),
        true,
        |chars| chars.has_subtype(Subtype::Aura),
        library::Rest::BottomRandom,
    )?;
    Ok(())
}

/// "Whenever an Aura you control becomes attached to a creature you control" (CR 603.2, 303.4): an Aura this ability's controller
/// controls became attached - entering attached as an Aura spell resolves, or moved - to a creature that they control, both read as
/// they are once it is attached. About that creature.
fn aura_you_control_becomes_attached_to_a_creature_you_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attached { attachment: aura, to: Target::Object(host), .. } = *event else { return None };
    let qualifies = q.is_on_battlefield(host)
        && q.chars(host).is(CardType::Creature)
        && q.chars(aura).has_subtype(Subtype::Aura)
        && q.controller(aura) == me.controller
        && q.controller(host) == me.controller;
    if qualifies { Fired::about(Target::Object(host)) } else { None }
}

/// "Create a 1/1 white Human Soldier creature token" (CR 111.1): the ability's controller creates it.
fn create_a_human_soldier(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN_SOLDIER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            look_for_an_aura,
            "When Siona enters, look at the top seven cards of your library. You may reveal an Aura card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.",
        ),
        triggered(
            when_asked(EventMask::ATTACHED, aura_you_control_becomes_attached_to_a_creature_you_control),
            create_a_human_soldier,
            "Whenever an Aura you control becomes attached to a creature you control, create a 1/1 white Human Soldier creature token.",
        ),
    ],
    ..oracle::SIONA_CAPTAIN_OF_THE_PYLEAS
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER];
