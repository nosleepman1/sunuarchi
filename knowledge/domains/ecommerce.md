# Playbook Domaine — E-commerce & Marketplace (UEMOA / Sénégal)

## Entités métier incontournables (3FN)
- `Utilisateur`, `Boutique` / `Vendeur`, `Categorie`, `Produit`, `VarianteProduit`, `Panier`, `Commande`, `LigneCommande` (quantite, prix_unitaire_fige), `Paiement` (Wave, Orange Money, Cash à la livraison), `Livraison`, `Livreur`, `Avis`, `Promotion` / `CodePromo`.
## Règles métier clés
- Toujours figer `prix_unitaire` sur `LigneCommande` (jamais recalculer depuis le prix courant du produit).
- Gérer les commissions marketplace (`taux_commission_pct`) et reversements vendeurs (`Reversement`).
- Idempotence stricte sur les webhooks Wave / Orange Money (`reference_externe UNIQUE`).
- Cache Redis sur le catalogue et les facettes recherche (TTL 5 min) ; **jamais de cache sur stock critique et paiements**.
