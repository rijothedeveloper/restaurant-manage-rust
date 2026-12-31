.PHONY: db-up db-down migrate prepare seed run check dev dev-backend dev-frontend certs doctor

db-up db-down migrate prepare seed run check dev dev-backend dev-frontend certs doctor:
	@sh dev/local.sh $@
