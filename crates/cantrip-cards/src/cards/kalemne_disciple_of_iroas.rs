use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell with mana value 5 or greater" (CR 603.2, 202.3): a creature spell cast by the source's
/// controller whose mana value, as it stands on the stack, is 5 or more. Checked as the spell is cast (CR 601.2i).
fn you_cast_creature_spell_with_mana_value_five_or_greater(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    if *player != me.controller || !q.chars(*spell).is(CardType::Creature) {
        return None;
    }
    if q.mana_value(*spell) >= 5 { Fired::PLAIN } else { None }
}

/// "Kalemne gets +1/+1 for each experience counter you have." (CR 613.4c): a static ability in layer 7c, counting the experience
/// counters its controller has as the layers apply (CR 613.1).
fn plus_one_for_each_experience_counter_you_have(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = q.state().player(q.controller(source)).experience() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_creature_spell_with_mana_value_five_or_greater),
        effects::get_an_experience_counter,
        "Whenever you cast a creature spell with mana value 5 or greater, you get an experience counter.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        plus_one_for_each_experience_counter_you_have,
        "Kalemne gets +1/+1 for each experience counter you have.",
    )],
    ..oracle::KALEMNE_DISCIPLE_OF_IROAS
};
