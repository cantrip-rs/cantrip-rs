use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, effects, history, triggers};
use cantrip_oracle as oracle;

/// "{T}: Add two mana in any combination of colors. Spend this mana only to cast Dragon creature spells." Each mana is a color
/// chosen as the ability resolves, repeats allowed (CR 106.1b), and pays only for casting a spell that is a creature spell and
/// a Dragon on the stack, whatever part of its cost (CR 106.6, 601.2g). "Dragon" is a word of its text, read through its words
/// (CR 612.2).
fn add_two_for_dragon_creatures(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let dragon = g.words(asker.source).subtype(Subtype::Dragon);
    let restriction = ManaRestriction::Subtypes(SubtypeSpells { creature: true, ..SubtypeSpells::of(dragon) });
    for color in cantrip_mechanics::choose_colors(g, asker.controller, asker.source, ColorSet(0b11111), 2)? {
        g.add_restricted_mana(asker.controller, color.mana(), 1, restriction);
    }
    Ok(())
}

/// "Once during each of your turns, you may cast a Dragon creature spell from your graveyard" (CR 601.3, 604.1): on its
/// controller's turn only, one cast by this ability a turn, asked of the history, and a Dragon creature card as it would be
/// cast (CR 601.3e) in its controller's own graveyard.
fn cast_a_dragon_creature_once_each_turn(q: &dyn Query, asker: &Asker, card: ObjectId, player: PlayerId) -> Option<Cost> {
    if q.state().turn.active != asker.controller
        || history::permission_used_this_turn(q, asker)
        || !q.chars(card).has_subtype(q.words(asker.source).subtype(Subtype::Dragon))
    {
        return None;
    }
    cast_from_your_graveyard::card_of_type::<{ CardType::Creature as u8 }>(q, asker, card, player)
}

/// "Whenever you cast a Dragon creature spell from your graveyard" (CR 601.2i, 603.2): whatever let it be cast, judged as it
/// stands on the stack. The spell is the trigger's subject ("it").
fn dragon_creature_spell_from_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::you_cast_a_spell_from_your_graveyard(q, me, event)?;
    let Event::SpellCast { spell, .. } = event else { return None };
    let spell = q.chars(*spell);
    (spell.is(CardType::Creature) && spell.has_subtype(q.words(me.source).subtype(Subtype::Dragon))).then_some(fired)
}

/// "It gains "When this creature dies, exile it."" (CR 611.2a, 400.7a): the spell has the ability, and so does the permanent it
/// becomes, whatever that permanent is later. A spell already gone gains nothing (CR 400.7).
fn it_gains_exile_when_it_dies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    g.add_effect(item.object, spell, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::Indefinite);
    Ok(())
}

/// "When this creature dies, exile it" (CR 700.4): the card it became in the graveyard, if it is still there.
fn exile_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::exile_what_it_became(g, item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP,
            add_by(add_two_for_dragon_creatures)
                .yields_any(2)
                .only_for(ManaRestriction::Subtypes(SubtypeSpells { creature: true, ..SubtypeSpells::of(Subtype::Dragon) })),
            "{T}: Add two mana in any combination of colors. Spend this mana only to cast Dragon creature spells.",
        ),
        triggered(
            when_asked(EventMask::SPELL_CAST, dragon_creature_spell_from_your_graveyard),
            it_gains_exile_when_it_dies,
            "Whenever you cast a Dragon creature spell from your graveyard, it gains \"When this creature dies, exile it.\"",
        ),
    ],
    granted_ways: &[GrantedWay {
        text: "Once during each of your turns, you may cast a Dragon creature spell from your graveyard.",
        cost: cast_a_dragon_creature_once_each_turn,
        permission: true,
        ..GrantedWay::CAST
    }],
    delayed: &[triggered(triggers::THIS_DIES, exile_it, "When this creature dies, exile it.")],
    ..oracle::RIVAZ_OF_THE_CLAW
};
