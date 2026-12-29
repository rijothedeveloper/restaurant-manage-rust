.PHONY: db-up db-down migrate prepare seed run check dev dev-backend dev-frontend certs

db-up db-down migrate prepare seed run check dev dev-backend dev-frontend certs:
	@sh dev/local.sh $@
