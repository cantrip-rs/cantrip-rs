use cantrip_api::*;
use cantrip_mechanics::{attach, choose, morph, select, targets};
use cantrip_oracle as oracle;

/// "Enchanted creature has deathtouch and indestructible" (CR 702.2, 702.12, layer 6).
fn deathtouch_and_indestructible(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Deathtouch).with(Keyword::Indestructible);
}

/// "As this Aura is turned face up, you may attach it to a creature" (CR 708.11, 701.3a, 303.4): while it turns up, before anyone could act
/// or a state-based action could put it into the graveyard. It targets nothing, so hexproof and shroud do not matter, but only a creature
/// it could enchant is offered (the rulings).
fn may_attach_it_to_a_creature(g: &mut dyn Game, asker: &Asker) {
    let hosts: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| targets::is_a_creature(g, Target::Object(id)) && g.can_attach(asker.source, id)).collect();
    let one = select::creature_cards(select::up_to(1));
    let Ok(chosen) = choose::select(g, asker.controller, asker.source, Purpose::Attach, hosts, one) else { return };
    if let Some(&host) = chosen.first() {
        g.attach(asker.source, host);
    }
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    ways: &[morph::way(Cost::sacrifice(1, targets::filters::another_creature), "Morph\u{2014}Sacrifice another creature.")],
    as_turned_face_up: Some(may_attach_it_to_a_creature),
    statics: &[static_ability(Layer::Ability, attach::attached_object, deathtouch_and_indestructible, "Enchanted creature has deathtouch and indestructible.")],
    ..oracle::GIFT_OF_DOOM
};
